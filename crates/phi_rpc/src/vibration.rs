use phi_core::World;
use phi_input::{stop_vibration, vibrate, MotorLevels, Pulse, Vibration};
use serde::Deserialize;
use serde_json::Value;

use crate::vibration_answer::VibrationAnswer;
use crate::RpcErrorObject;

const STRENGTH_EXAMPLE: &str = r#"{ "strength": 0.5, "seconds": 0.2 }"#;
const LEVELS_EXAMPLE: &str = r#"{ "low": 0.8, "high": 0.2, "seconds": 0.2 }"#;

/// A pulse in the form of `Input.vibrate()` of a script: one strength, or a low and a high level.
#[derive(Deserialize)]
struct VibrateParams {
    strength: Option<f32>,
    low: Option<f32>,
    high: Option<f32>,
    seconds: f32,
}

impl VibrateParams {
    fn pulse(self) -> Result<Pulse, RpcErrorObject> {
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

pub(crate) fn state(world: &World) -> Result<Value, RpcErrorObject> {
    answer(world)
}

pub(crate) fn play(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let params: VibrateParams =
        serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    let pulse = params.pulse()?;
    resource(world)?;
    vibrate(world, pulse);
    answer(world)
}

pub(crate) fn stop(world: &mut World) -> Result<Value, RpcErrorObject> {
    resource(world)?;
    stop_vibration(world);
    answer(world)
}

fn resource(world: &World) -> Result<&Vibration, RpcErrorObject> {
    world.get_resource::<Vibration>().ok_or_else(|| {
        RpcErrorObject::server_error(
            "the tools cannot use the vibration, because this app has no input plugin and no \
             Vibration",
        )
    })
}

fn answer(world: &World) -> Result<Value, RpcErrorObject> {
    let answer = VibrationAnswer::from(resource(world)?);
    serde_json::to_value(answer).map_err(RpcErrorObject::server_error)
}
