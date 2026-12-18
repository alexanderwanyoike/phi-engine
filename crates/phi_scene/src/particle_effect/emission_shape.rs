use phi_core::Vec3;
use serde::Deserialize;

use super::effect_vector::read_vector;

/// Where an emitter starts its particles. The scale of the entity scales the shape.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EmissionShape {
    #[default]
    Point,
    Sphere {
        radius: f32,
    },
    SphereSurface {
        radius: f32,
    },
    Box {
        /// Half sizes.
        #[serde(deserialize_with = "read_vector")]
        extents: Vec3,
    },
    Ring {
        radius: f32,
        thickness: f32,
    },
}
