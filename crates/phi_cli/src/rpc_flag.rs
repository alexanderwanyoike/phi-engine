use serde_json::{json, Value};

use crate::flag::Flag;
use crate::rpc_request_error::RpcRequestError;

/// A flag of a `phi rpc` command and the field of the call that it sets.
#[derive(Clone, Copy)]
pub(crate) struct RpcFlag {
    pub(crate) flag: Flag,
    pub(crate) field: &'static str,
    value: FieldValue,
}

#[derive(Clone, Copy)]
enum FieldValue {
    /// The value that the flag sets.
    Fixed(bool),
    /// The value that the text after the flag gives.
    Read(fn(&str) -> Result<Value, RpcRequestError>),
}

impl RpcFlag {
    pub(crate) const fn switch(name: &'static str, field: &'static str, value: bool) -> Self {
        Self {
            flag: Flag::switch(name),
            field,
            value: FieldValue::Fixed(value),
        }
    }

    pub(crate) const fn value(
        name: &'static str,
        field: &'static str,
        read: fn(&str) -> Result<Value, RpcRequestError>,
    ) -> Self {
        Self {
            flag: Flag::value(name),
            field,
            value: FieldValue::Read(read),
        }
    }

    /// The JSON of the field. `text` is the value after the flag.
    pub(crate) fn json(&self, text: &str) -> Result<Value, RpcRequestError> {
        match self.value {
            FieldValue::Fixed(value) => Ok(json!(value)),
            FieldValue::Read(read) => read(text),
        }
    }
}
