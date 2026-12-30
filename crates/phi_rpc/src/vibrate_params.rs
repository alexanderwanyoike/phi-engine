use phi_input::{MotorLevels, Pulse};
use serde::Deserialize;

use crate::RpcErrorObject;

const STRENGTH_EXAMPLE: &str = r#"{ "strength": 0.5, "seconds": 0.2 }"#;
const LEVELS_EXAMPLE: &str = r#"{ "low": 0.8, "high": 0.2, "seconds": 0.2 }"#;

/// A pulse in the form of `Input.vibrate()` of a script: one strength, or a low and a high level.
#[derive(Deserialize)]
pub struct VibrateParams {
    strength: Option<f32>,
    low: Option<f32>,
    high: Option<f32>,
    seconds: f32,
}

impl VibrateParams {
    /// Checks all values with the rules of `Input.vibrate()` of a script.
    pub fn pulse(self) -> Result<Pulse, RpcErrorObject> {
        let levels = match (self.strength, self.low, self.high) {
            (Some(strength), None, None) => MotorLevels::new(strength, strength),
            (None, Some(low), Some(high)) => MotorLevels::new(low, high),
            (Some(_), _, _) => {
                return Err(invalid(format!(
                    "needs one strength or a low and a high level, not both, such as \
                     {STRENGTH_EXAMPLE} or {LEVELS_EXAMPLE}"
                )))
            }
            (None, None, None) => return Err(missing("a strength", STRENGTH_EXAMPLE)),
            (None, None, Some(_)) => return Err(missing("a low level", LEVELS_EXAMPLE)),
            (None, Some(_), None) => return Err(missing("a high level", LEVELS_EXAMPLE)),
        };
        levels
            .and_then(|levels| Pulse::new(levels, self.seconds))
            .map_err(RpcErrorObject::invalid_params)
    }
}

fn missing(kind: &str, example: &str) -> RpcErrorObject {
    invalid(format!("needs {kind} from 0 to 1, such as {example}"))
}

fn invalid(rule: String) -> RpcErrorObject {
    RpcErrorObject::invalid_params(format!("input.vibrate (in MCP input_vibrate) {rule}"))
}
