// `dim2` and `dim3` load `requests.rs` on purpose, each with its own module `dim`.
#![allow(clippy::duplicate_mod)]

mod dim2;
mod dim3;

use std::collections::HashMap;
use std::fmt::Display;

use phi_core::{Entity, EntityHashMap};
use serde::{Deserialize, Serialize};

use crate::phase_calls::PhaseCalls;
use crate::script_phase::ScriptPhase;

pub(crate) const PHYSICS_GLOBAL: &str = "__phiPhysics";

/// The dimension is on the outside, so one read gives the request with its types.
#[derive(Deserialize)]
enum Request {
    #[serde(rename = "2d")]
    Two(dim2::Request),
    #[serde(rename = "3d")]
    Three(dim3::Request),
}

/// What a call reads from the script phase, besides the physics world.
pub(crate) struct CallScene<'a> {
    pub(crate) phase: ScriptPhase,
    pub(crate) fixed_dt: f32,
    pub(crate) js_to_world: &'a HashMap<i64, Entity>,
    pub(crate) world_to_js: &'a EntityHashMap<i64>,
}

impl PhaseCalls {
    pub(crate) fn call(&self, input: &str) -> String {
        let mut slot = self.0.borrow_mut();
        let Some(context) = slot.as_mut() else {
            return refuse("Physics can only run during a script phase.");
        };
        let request = match serde_json::from_str(input) {
            Ok(request) => request,
            Err(error) => return refuse(format!("Invalid physics request: {error}")),
        };
        let scene = CallScene {
            phase: context.phase,
            fixed_dt: context.fixed_dt,
            js_to_world: &context.js_to_world,
            world_to_js: &context.world_to_js,
        };
        match request {
            Request::Two(request) => answer(request.run(context.physics.two.as_mut(), &scene)),
            Request::Three(request) => answer(request.run(context.physics.three.as_mut(), &scene)),
        }
    }
}

fn refuse(error: impl Display) -> String {
    answer::<()>(Err(error))
}

fn answer<Response: Serialize>(result: Result<Response, impl Display>) -> String {
    let result = result.map_err(|error| error.to_string());
    serde_json::to_string(&result).expect("physics answers contain only JSON values")
}
