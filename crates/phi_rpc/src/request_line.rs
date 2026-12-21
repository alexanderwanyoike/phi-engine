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
    let error = match phi_json::parse::<RpcRequest>(line) {
        Ok(request) if request.jsonrpc == "2.0" => return RequestLine::Call(request),
        Ok(_) => return RequestLine::Close(wrong_version()),
        Err(error) => error,
    };
    if is_in_params(error.path()) {
        // The check found no repeated key before the one in params, so the request fields are
        // as the client sent them. A derived struct refuses a repeated field itself.
        let head = serde_json::from_slice::<RequestHead>(line);
        return match head {
            Ok(head) if head.jsonrpc == "2.0" => RequestLine::Refuse(RpcResponse::err(
                head.id.unwrap_or(Value::Null),
                INVALID_PARAMS,
                format!("invalid params: {error}"),
            )),
            _ => RequestLine::Close(wrong_version()),
        };
    }
    let code = if error.classify() == Category::Data {
        -32600
    } else {
        -32700
    };
    RequestLine::Close(RpcResponse::err(
        Value::Null,
        code,
        format!("invalid request: {error}"),
    ))
}

fn wrong_version() -> RpcResponse {
    RpcResponse::err(Value::Null, -32600, "the request must use JSON-RPC 2.0")
}

fn is_in_params(path: &str) -> bool {
    path.strip_prefix("params")
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
}
