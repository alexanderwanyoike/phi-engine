//! The physics tools. They ask what is at a place, change and push a body and change the settings.

// `dim2` and `dim3` load `queries.rs` on purpose, each with its own module `dim`.
#![allow(clippy::duplicate_mod)]

mod components;
mod dim2;
mod dim3;
mod found_entity;
mod impulse;
mod joint;
mod query_args;
mod settings;

use phi_core::World;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::RpcErrorObject;
pub(crate) use components::{set_body, set_character_body, set_collider};
pub(crate) use impulse::apply_impulse;
pub(crate) use joint::set_joint;
use query_args::{Dimension, OverlapArgs, RayCastArgs, ShapeCastArgs};
pub(crate) use settings::{set_settings, settings};

const RAY_CAST: &str = "physics.ray_cast";
const SHAPE_CAST: &str = "physics.shape_cast";
const OVERLAP: &str = "physics.overlap";
const APPLY_IMPULSE: &str = "physics.apply_impulse";
const SET_BODY: &str = "physics.set_body";
const SET_CHARACTER_BODY: &str = "physics.set_character_body";
const SET_COLLIDER: &str = "physics.set_collider";
const SET_JOINT: &str = "physics.set_joint";
const SETTINGS: &str = "physics.settings";
const SET_SETTINGS: &str = "physics.set_settings";

pub(crate) fn ray_cast(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: RayCastArgs = arguments(RAY_CAST, params)?;
    match args.dimension {
        Dimension::Two => dim2::ray_cast(world, args),
        Dimension::Three => dim3::ray_cast(world, args),
    }
}

pub(crate) fn shape_cast(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: ShapeCastArgs = arguments(SHAPE_CAST, params)?;
    match args.ray.dimension {
        Dimension::Two => dim2::shape_cast(world, args),
        Dimension::Three => dim3::shape_cast(world, args),
    }
}

pub(crate) fn overlap(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: OverlapArgs = arguments(OVERLAP, params)?;
    match args.dimension {
        Dimension::Two => dim2::overlap(world, args),
        Dimension::Three => dim3::overlap(world, args),
    }
}

/// `base` with the given fields. The result reads itself with the checks of its file form.
fn with_changes<T: Serialize + DeserializeOwned>(
    method: &'static str,
    base: &T,
    changes: &Map<String, Value>,
) -> Result<T, RpcErrorObject> {
    let mut fields = serde_json::to_value(base).map_err(RpcErrorObject::server_error)?;
    for (field, value) in changes {
        fields[field] = value.clone();
    }
    arguments(method, fields)
}

fn arguments<T: DeserializeOwned>(
    method: &'static str,
    params: Value,
) -> Result<T, RpcErrorObject> {
    serde_json::from_value(params)
        .map_err(|error| RpcErrorObject::invalid_params(format!("{method}: {error}")))
}
