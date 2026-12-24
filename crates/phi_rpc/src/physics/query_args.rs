//! The arguments of the physics queries, for both dimensions.

use phi_core::{Entity, World};
use phi_scene::SceneError;
use serde::Deserialize;
use serde_json::Value;

use crate::RpcErrorObject;

#[derive(Clone, Copy, Deserialize)]
pub(super) enum Dimension {
    #[serde(rename = "2d")]
    Two,
    #[serde(rename = "3d")]
    Three,
}

/// A vector stays a list of numbers here, so that the error of a wrong count can name the dimension.
#[derive(Deserialize)]
pub(super) struct RayCastArgs {
    pub(super) dimension: Dimension,
    pub(super) from: Vec<f32>,
    pub(super) direction: Vec<f32>,
    pub(super) max_distance: f32,
    #[serde(flatten)]
    pub(super) filter: FilterArgs,
}

#[derive(Deserialize)]
pub(super) struct ShapeCastArgs {
    /// Each dimension has its own shapes.
    pub(super) shape: Value,
    #[serde(flatten)]
    pub(super) ray: RayCastArgs,
}

#[derive(Deserialize)]
pub(super) struct OverlapArgs {
    pub(super) dimension: Dimension,
    pub(super) shape: Value,
    pub(super) position: Vec<f32>,
    #[serde(flatten)]
    pub(super) filter: FilterArgs,
}

#[derive(Deserialize)]
pub(super) struct FilterArgs {
    pub(super) mask: Option<Vec<String>>,
    #[serde(default)]
    exclude: Vec<u64>,
    #[serde(default)]
    pub(super) include_sensors: bool,
}

impl FilterArgs {
    pub(super) fn excluded(&self, world: &World) -> Result<Vec<Entity>, RpcErrorObject> {
        self.exclude
            .iter()
            .map(|&id| {
                let entity = Entity::from_u64(id);
                if world.is_alive(entity) {
                    Ok(entity)
                } else {
                    Err(RpcErrorObject::server_error(SceneError::EntityNotFound(id)))
                }
            })
            .collect()
    }
}
