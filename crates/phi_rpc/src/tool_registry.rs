use std::sync::LazyLock;

use jsonschema::{error::ValidationErrorKind, ValidationError, Validator};
use serde_json::{json, Value};

use crate::{tool_schemas::raw_tool_definitions, RpcErrorObject, INVALID_PARAMS};

struct Tool {
    definition: Value,
    validator: Validator,
}

static TOOLS: LazyLock<Vec<Tool>> = LazyLock::new(|| {
    let definitions = raw_tool_definitions();
    definitions
        .as_array()
        .expect("the built-in tool definitions are an array")
        .iter()
        .map(|definition| {
            let mut definition = definition.clone();
            definition["inputSchema"]["additionalProperties"] = json!(false);
            let validator = jsonschema::validator_for(&definition["inputSchema"])
                .expect("a built-in input schema must be valid");
            Tool {
                definition,
                validator,
            }
        })
        .collect()
});

/// Finds the native RPC method of an advertised MCP tool.
pub fn map_tool_to_rpc_method(tool_name: &str) -> Option<&'static str> {
    TOOLS.iter().find_map(|tool| {
        (tool.definition["name"] == tool_name)
            .then(|| tool.definition["rpcMethod"].as_str())
            .flatten()
    })
}

/// Gives the MCP descriptions and schemas without the internal method names.
pub fn tool_definitions() -> Value {
    Value::Array(
        TOOLS
            .iter()
            .map(|tool| {
                let mut definition = tool.definition.clone();
                definition
                    .as_object_mut()
                    .expect("a built-in tool definition is an object")
                    .remove("rpcMethod");
                definition
            })
            .collect(),
    )
}

/// Validates both MCP and native RPC arguments against the advertised schema.
pub fn validate_rpc_params(method: &str, params: &Value) -> Result<(), RpcErrorObject> {
    let Some(tool) = TOOLS
        .iter()
        .find(|tool| tool.definition["rpcMethod"] == method)
    else {
        return Err(RpcErrorObject {
            code: -32000,
            message: format!("unknown RPC method: {method}"),
        });
    };
    let empty = json!({});
    let params = if params.is_null() { &empty } else { params };
    // Prefer an unlisted argument to a missing required one, so a typo gives the accepted names.
    let error = tool.validator.iter_errors(params).min_by_key(|error| {
        !matches!(
            error.kind(),
            ValidationErrorKind::AdditionalProperties { .. }
        )
    });
    let Some(error) = error else {
        return Ok(());
    };
    Err(RpcErrorObject {
        code: INVALID_PARAMS,
        message: format!(
            "invalid {method} params: {}",
            describe_error(&tool.definition["inputSchema"], &error)
        ),
    })
}

fn describe_error(schema: &Value, error: &ValidationError<'_>) -> String {
    let path = error.instance_path().as_str();
    let field = if path.is_empty() { "arguments" } else { path };
    let parent_schema = error
        .schema_path()
        .as_str()
        .rsplit_once('/')
        .and_then(|(parent, _)| schema.pointer(parent));

    match error.kind() {
        ValidationErrorKind::AdditionalProperties { unexpected } => {
            let names = parent_schema
                .and_then(|schema| schema["properties"].as_object())
                .map(|properties| properties.keys().cloned().collect::<Vec<_>>())
                .unwrap_or_default();
            let accepted = if names.is_empty() {
                "none".to_owned()
            } else {
                names.join(", ")
            };
            format!(
                "{field} contains unlisted argument(s): {}. Accepted names: {accepted}.",
                unexpected.join(", ")
            )
        }
        ValidationErrorKind::Minimum { .. } | ValidationErrorKind::Maximum { .. } => {
            match parent_schema
                .and_then(|schema| Some((schema.get("minimum")?, schema.get("maximum")?)))
            {
                Some((minimum, maximum)) => {
                    format!("{field} must be between {minimum} and {maximum}.")
                }
                None => format!("{field}: {error}"),
            }
        }
        ValidationErrorKind::Enum { options } => {
            let choices = options
                .as_array()
                .expect("enum entries are an array")
                .iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join(" or ");
            format!("{field} must be {choices}.")
        }
        _ => format!("{field}: {error}"),
    }
}
