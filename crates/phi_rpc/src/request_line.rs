use phi_json::JsonError;
use serde::Deserialize;
use serde_json::error::Category;
use serde_json::Value;

use crate::protocol::{RpcRequest, RpcResponse, INVALID_PARAMS};

/// What the server does with one line of a client after the login.
pub(crate) enum RequestLine {
    Call(RpcRequest),
    /// The request is valid but its params are not. The connection stays open.
    Refuse(RpcResponse),
    /// The line is not a valid request. The server replies and closes the connection.
    Close(RpcResponse),
}

/// The fields of a request without its params.
#[derive(Deserialize)]
struct RequestHead {
    jsonrpc: String,
    #[serde(default)]
    id: Option<Value>,
}

pub(crate) fn read_request_line(line: &[u8]) -> RequestLine {
    match phi_json::parse::<RpcRequest>(line) {
        Ok(request) if request.jsonrpc == "2.0" => RequestLine::Call(request),
        Ok(_) => RequestLine::Close(wrong_version()),
        Err(error) => match refusal(line, &error) {
            Refusal::Params(reply) => RequestLine::Refuse(reply),
            Refusal::Request(reply) => RequestLine::Close(reply),
        },
    }
}

/// The JSON-RPC reply to a line that the checked JSON parse refuses.
pub enum Refusal {
    /// `-32602` with the id of the request: the request is valid, but its params are not.
    Params(RpcResponse),
    /// `-32600` or `-32700` with no id: the line is not a valid request.
    Request(RpcResponse),
}

impl Refusal {
    #[must_use]
    pub fn into_reply(self) -> RpcResponse {
        match self {
            Self::Params(reply) | Self::Request(reply) => reply,
        }
    }
}

/// The reply to `line`, which `phi_json::parse` refused with `error`.
#[must_use]
pub fn refusal(line: &[u8], error: &JsonError) -> Refusal {
    if error.classify() == Category::Data && is_in_params(error.path()) {
        // The check found no repeated key before the one in params, so the request fields are
        // as the client sent them. A derived struct refuses a repeated field itself.
        return match serde_json::from_slice::<RequestHead>(line) {
            Ok(head) if head.jsonrpc == "2.0" => Refusal::Params(RpcResponse::err(
                head.id.unwrap_or(Value::Null),
                INVALID_PARAMS,
                format!("invalid params: {error}"),
            )),
            Ok(_) => Refusal::Request(wrong_version()),
            Err(head_error) => {
                Refusal::Request(invalid_request(&head_error, head_error.classify()))
            }
        };
    }
    Refusal::Request(invalid_request(error, error.classify()))
}

/// `-32600` for JSON that is not a request, and `-32700` for text that is not JSON.
fn invalid_request(error: &impl std::fmt::Display, category: Category) -> RpcResponse {
    let code = if category == Category::Data {
        -32600
    } else {
        -32700
    };
    RpcResponse::err(Value::Null, code, format!("invalid request: {error}"))
}

fn wrong_version() -> RpcResponse {
    RpcResponse::err(Value::Null, -32600, "the request must use JSON-RPC 2.0")
}

fn is_in_params(path: &str) -> bool {
    path.strip_prefix("params")
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
}
