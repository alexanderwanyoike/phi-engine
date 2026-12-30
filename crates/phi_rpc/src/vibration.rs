use phi_core::World;
use phi_input::{stop_vibration, vibrate, Vibration};
use serde_json::Value;

use crate::vibration_answer::VibrationAnswer;
use crate::{RpcErrorObject, VibrateParams};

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
