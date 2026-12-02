use std::io::{self, BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use phi_core::App;
use serde_json::{Value, json};

use crate::dispatch::RpcDispatcher;
use crate::protocol::{AUTHENTICATE_METHOD, RpcRequest, RpcResponse};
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

/// Live local TCP JSON-RPC 2.0 server that can run alongside a windowed game or headless server.
///
/// Incoming requests are received on lightweight I/O threads and drained synchronously on the
/// engine's main loop via `poll(&mut app)` so `World` never needs coarse locking.
pub struct RpcTcpServer {
    session: RpcSession,
    rx: Receiver<PendingCall>,
    dispatcher: RpcDispatcher,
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
                    let started = thread::Builder::new()
                        .name("phi-rpc-client".to_string())
                        .spawn(move || handle_client(stream, &token, &place, conn_tx));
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
        })
    }

    pub fn session(&self) -> &RpcSession {
        &self.session
    }

    /// Drains all pending RPC calls and executes them directly against `app`.
    pub fn poll(&mut self, app: &mut App) {
        while let Ok(call) = self.rx.try_recv() {
            let id = call.request.id.unwrap_or(Value::Null);
            let resp = match self
                .dispatcher
                .dispatch(app, &call.request.method, call.request.params)
            {
                Ok(val) => RpcResponse::ok(id, val),
                Err(msg) => RpcResponse::err(id, -32000, msg),
            };
            let _ = call.reply_tx.send(resp);
        }
    }
}

fn send(writer: &mut TcpStream, response: &RpcResponse) -> io::Result<()> {
    writeln!(writer, "{}", serde_json::to_string(response)?)
}

/// Reads one line before the time limit. A time limit for each read is not sufficient, because
/// a client can send one byte at a time.
fn read_first_line(reader: &mut BufReader<TcpStream>) -> io::Result<Vec<u8>> {
    let deadline = Instant::now() + AUTHENTICATION_TIMEOUT;
    let mut line = Vec::new();
    loop {
        let time_left = deadline
            .checked_duration_since(Instant::now())
            .filter(|left| !left.is_zero())
            .ok_or(io::ErrorKind::TimedOut)?;
        reader.get_ref().set_read_timeout(Some(time_left))?;
        let available = reader.fill_buf()?;
        if available.is_empty() {
            return Ok(line);
        }
        let end = available.iter().position(|&byte| byte == b'\n');
        let used = end.map_or(available.len(), |index| index + 1);
        line.extend_from_slice(&available[..used]);
        reader.consume(used);
        if line.len() as u64 > MAX_AUTHENTICATION_BYTES {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if end.is_some() {
            return Ok(line);
        }
    }
}

/// Reads the first request, and returns true only if it has the correct token.
fn authenticate(
    reader: &mut BufReader<TcpStream>,
    writer: &mut TcpStream,
    token: &RpcToken,
) -> io::Result<bool> {
    let line = read_first_line(reader)?;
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
    send(writer, &RpcResponse::ok(id, json!({ "authenticated": true })))?;
    Ok(true)
}

fn handle_client(
    stream: TcpStream,
    token: &RpcToken,
    waiting: &AtomicUsize,
    tx: Sender<PendingCall>,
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
                let resp = RpcResponse::err(Value::Null, -32600, "the request must use JSON-RPC 2.0");
                let _ = send(&mut writer, &resp);
                break;
            }
            Err(err) => {
                let resp = RpcResponse::err(Value::Null, -32700, format!("parse error: {err}"));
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

        if let Ok(resp) = reply_rx.recv() {
            if send(&mut writer, &resp).is_err() {
                break;
            }
        }
    }
}
