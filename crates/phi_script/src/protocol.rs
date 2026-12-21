use crate::bridge::{RuntimeCommand, StepPayload};
use crate::ScriptError;

/// The global step function of the runtime.
pub(crate) const STEP_GLOBAL: &str = "__phiStep";

/// The global that the runtime sets to its script protocol version when its bundle loads.
pub(crate) const PROTOCOL_GLOBAL: &str = "__phiProtocolVersion";

/// The version of the step data and the commands between Rust and the runtime in the
/// `phi-engine` package. Change it together with `PROTOCOL_VERSION` in
/// `sdk/runtime/protocol.ts` when one side can no longer read the data of the other side.
pub(crate) const SCRIPT_PROTOCOL_VERSION: u32 = 40;

/// Tells the developer which versions do not agree and how to make them agree. `found` is
/// `None` for a package that is older than the protocol version.
pub(crate) fn mismatch_message(found: Option<u32>) -> String {
    let engine = env!("CARGO_PKG_VERSION");
    let package = match found {
        Some(version) => format!("uses script protocol {version}"),
        None => "sets no script protocol version".to_owned(),
    };
    format!(
        "The phi-engine package {package}, but this phi ({engine}) uses script protocol \
         {SCRIPT_PROTOCOL_VERSION}. Run `yarn add phi-engine@{engine}` in the game folder, or \
         update phi to the version of the package. Then start the game again."
    )
}

/// Accepts only a bundle with the script protocol of this engine. A bundle with another
/// protocol gives an error before its first step, because its step can fail on the step data
/// of this protocol.
pub(crate) fn check_version(found: Option<u32>) -> Result<(), ScriptError> {
    if found == Some(SCRIPT_PROTOCOL_VERSION) {
        Ok(())
    } else {
        Err(ScriptError::ProtocolMismatch { found })
    }
}

/// The step data as the JSON text that the step function of the runtime reads.
pub(crate) fn encode_step(payload: &StepPayload<'_>) -> Result<String, ScriptError> {
    serde_json::to_string(payload).map_err(|e| ScriptError::Runtime(e.to_string()))
}

/// The commands in the JSON text that the step function of the runtime gives.
pub(crate) fn decode_commands(json: &str) -> Result<Vec<RuntimeCommand>, ScriptError> {
    phi_json::parse(json.as_bytes())
        .map_err(|e| ScriptError::Runtime(format!("invalid runtime command payload: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_with_a_key_two_times_give_the_path_of_the_key() {
        let error = decode_commands(r#"[{"op":"sync_entity","id":1,"name":"a","name":"b"}]"#)
            .expect_err("a key two times is an error")
            .to_string();
        assert!(
            error.contains(r#"[0].name: the object has the key "name" two times"#),
            "{error}"
        );
    }
}
