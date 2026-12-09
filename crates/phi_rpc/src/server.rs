use std::io::{self, BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use phi_core::App;
use serde_json::{json, Value};

use crate::dispatch::RpcDispatcher;
use crate::line_reader::read_line_before;
use crate::protocol::{RpcRequest, RpcResponse, AUTHENTICATE_METHOD};
use crate::session::RpcSession;
use crate::token::RpcToken;

/// These limits prevent a client without the token from using much memory or time.
const MAX_AUTHENTICATION_BYTES: u64 = 1024;
const AUTHENTICATION_TIMEOUT: Duration = Duration::from_secs(5);
const MAX_WAITING_CLIENTS: usize = 16;
/// The wait after an error such as too many open files, so that the loop does not use all the CPU.
const ACCEPT_RETRY_DELAY: Duration = Duration::from_millis(50);

struct PendingCall {
    request: RpcRequest,
    reply_tx: Sender<RpcResponse>,
}

/// The function that tells the game that a request waits for `poll`.
type Wake = Arc<Mutex<Option<Box<dyn Fn() + Send>>>>;

/// Live local TCP JSON-RPC 2.0 server that can run alongside a windowed game or headless server.
///
/// Incoming requests are received on lightweight I/O threads and drained synchronously on the
/// engine's main loop via `poll(&mut app)` so `World` never needs coarse locking.
pub struct RpcTcpServer {
    session: RpcSession,
    rx: Receiver<PendingCall>,
    dispatcher: RpcDispatcher,
    wake: Wake,
}

impl RpcTcpServer {
    /// Starts a server on a free port that only this computer can use.
    pub fn start(dispatcher: RpcDispatcher) -> io::Result<Self> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let session = RpcSession {
            addr: listener.local_addr()?,
            token: RpcToken::generate()?,
        };
        let token = session.token.clone();
        let (tx, rx) = mpsc::channel::<PendingCall>();
        let waiting = Arc::new(AtomicUsize::new(0));
        let wake: Wake = Arc::new(Mutex::new(None));
        let client_wake = Arc::clone(&wake);

        thread::Builder::new()
            .name("phi-rpc-accept".to_string())
            .spawn(move || {
                for stream in listener.incoming() {
                    let stream = match stream {
                        Ok(stream) => stream,
                        Err(err) => {
                            tracing::warn!(%err, "The RPC server could not accept a connection");
                            thread::sleep(ACCEPT_RETRY_DELAY);
                            continue;
                        }
                    };
                    if waiting.fetch_add(1, Ordering::SeqCst) >= MAX_WAITING_CLIENTS {
                        waiting.fetch_sub(1, Ordering::SeqCst);
                        let busy = RpcResponse::err(Value::Null, -32002, "the server is busy");
                        let mut stream = stream;
                        let _ = send(&mut stream, &busy);
                        continue;
                    }
                    let conn_tx = tx.clone();
                    let token = token.clone();
                    let place = Arc::clone(&waiting);
                    let wake = Arc::clone(&client_wake);
                    let started = thread::Builder::new()
                        .name("phi-rpc-client".to_string())
                        .spawn(move || handle_client(stream, &token, &place, conn_tx, &wake));
                    if let Err(err) = started {
                        waiting.fetch_sub(1, Ordering::SeqCst);
                        tracing::warn!(%err, "The RPC server could not start a client thread");
                    }
                }
            })?;

        tracing::info!(addr = %session.addr, "Phi live JSON-RPC server listening");
        Ok(Self {
            session,
            rx,
            dispatcher,
            wake,
        })
    }

    pub fn session(&self) -> &RpcSession {
        &self.session
    }

    /// Calls `wake` on the thread of a client each time that its request waits for `poll`.
    pub fn wake_on_request(&mut self, wake: impl Fn() + Send + 'static) {
        *self.wake.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(wake));
    }

    /// Drains all pending RPC calls and executes them directly against `app`.
    pub fn poll(&mut self, app: &mut App) {
        while let Ok(call) = self.rx.try_recv() {
            let id = call.request.id.unwrap_or(Value::Null);
            let resp = match self.dispatcher.dispatch_with_code(
                app,
                &call.request.method,
                call.request.params,
            ) {
                Ok(val) => RpcResponse::ok(id, val),
                Err(error) => RpcResponse::err(id, error.code, error.message),
            };
            let _ = call.reply_tx.send(resp);
        }
    }
}

fn send(writer: &mut TcpStream, response: &RpcResponse) -> io::Result<()> {
    writeln!(writer, "{}", serde_json::to_string(response)?)
}

/// Reads the first request, and returns true only if it has the correct token.
fn authenticate(
    reader: &mut BufReader<TcpStream>,
    writer: &mut TcpStream,
    token: &RpcToken,
) -> io::Result<bool> {
    let deadline = Instant::now() + AUTHENTICATION_TIMEOUT;
    let line = read_line_before(reader, deadline, MAX_AUTHENTICATION_BYTES)?;
    reader.get_ref().set_read_timeout(None)?;

    let request = serde_json::from_slice::<RpcRequest>(&line).ok();
    let accepted = request.filter(|request| {
        request.jsonrpc == "2.0"
            && request.method == AUTHENTICATE_METHOD
            && request.params["token"]
                .as_str()
                .is_some_and(|candidate| token.matches(candidate))
    });
    let Some(request) = accepted else {
        let message = "the first request must authenticate with the token of this session";
        send(writer, &RpcResponse::err(Value::Null, -32001, message))?;
        return Ok(false);
    };
    let id = request.id.unwrap_or(Value::Null);
    send(
        writer,
        &RpcResponse::ok(id, json!({ "authenticated": true })),
    )?;
    Ok(true)
}

fn handle_client(
    stream: TcpStream,
    token: &RpcToken,
    waiting: &AtomicUsize,
    tx: Sender<PendingCall>,
    wake: &Wake,
) {
    let authenticated = stream.try_clone().and_then(|mut writer| {
        let mut reader = BufReader::new(stream);
        authenticate(&mut reader, &mut writer, token).map(|ok| ok.then_some((reader, writer)))
    });
    waiting.fetch_sub(1, Ordering::SeqCst);
    let (reader, mut writer) = match authenticated {
        Ok(Some(connection)) => connection,
        Ok(None) => return,
        Err(err) => {
            tracing::debug!(%err, "An RPC client did not authenticate");
            return;
        }
    };
    for line in reader.lines() {
        let Ok(line) = line else {
            break;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: RpcRequest = match serde_json::from_str::<RpcRequest>(trimmed) {
            Ok(r) if r.jsonrpc == "2.0" => r,
            Ok(_) => {
                let resp =
                    RpcResponse::err(Value::Null, -32600, "the request must use JSON-RPC 2.0");
                let _ = send(&mut writer, &resp);
                break;
            }
            Err(err) => {
                let code = if err.classify() == serde_json::error::Category::Data {
                    -32600
                } else {
                    -32700
                };
                let resp = RpcResponse::err(Value::Null, code, format!("invalid request: {err}"));
                let _ = send(&mut writer, &resp);
                // An HTTP request contains invalid lines before its body. Do not read the body.
                break;
            }
        };

        let (reply_tx, reply_rx) = mpsc::channel();
        if tx
            .send(PendingCall {
                request: req,
                reply_tx,
            })
            .is_err()
        {
            break;
        }
        if let Some(wake) = wake.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
            wake();
        }

        if let Ok(resp) = reply_rx.recv() {
            if send(&mut writer, &resp).is_err() {
                break;
            }
        }
    }
}
