use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::command_error::CommandError;

/// Reads the fields of a command that the bridge keeps as JSON until its handler runs.
pub(crate) fn read<T: DeserializeOwned>(raw: Value, op: &'static str) -> Result<T, CommandError> {
    serde_json::from_value(raw).map_err(|source| CommandError::Payload { op, source })
}
