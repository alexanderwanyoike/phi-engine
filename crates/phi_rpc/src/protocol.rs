use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The JSON-RPC code for an invalid method argument.
pub const INVALID_PARAMS: i32 = -32602;

/// The first request on each connection. Its `token` must be the token of the session.
pub const AUTHENTICATE_METHOD: &str = "session.authenticate";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcRequest {
    pub jsonrpc: String,
    #[serde(default)]
    pub id: Option<Value>,
    pub method: String,
    #[serde(default)]
    pub params: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcErrorObject {
    pub code: i32,
    pub message: String,
}

impl RpcErrorObject {
    pub(crate) fn invalid_params(message: impl std::fmt::Display) -> Self {
        Self {
            code: INVALID_PARAMS,
            message: message.to_string(),
        }
    }

    pub(crate) fn server_error(message: impl std::fmt::Display) -> Self {
        Self {
            code: -32000,
            message: message.to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RpcResponse {
    pub jsonrpc: String,
    pub id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<RpcErrorObject>,
}

impl RpcResponse {
    pub fn ok(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn err(id: Value, code: i32, message: impl Into<String>) -> Self {
        Self {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(RpcErrorObject {
                code,
                message: message.into(),
            }),
        }
    }
}
