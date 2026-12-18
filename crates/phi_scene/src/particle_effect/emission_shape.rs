use phi_core::Vec3;
use serde::Deserialize;

use super::effect_vector::read_vector;

/// Where an emitter starts its particles. The scale of the entity scales the shape.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(from = "ShapeForm")]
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
        extents: Vec3,
    },
    Ring {
        radius: f32,
        thickness: f32,
    },
}

// serde ignores the other fields of a unit variant in a tagged enum, so `point` is a struct.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum ShapeForm {
    Point {},
    Sphere {
        radius: f32,
    },
    SphereSurface {
        radius: f32,
    },
    Box {
        #[serde(deserialize_with = "read_vector")]
        extents: Vec3,
    },
    Ring {
        radius: f32,
        thickness: f32,
    },
}

impl From<ShapeForm> for EmissionShape {
    fn from(form: ShapeForm) -> Self {
        match form {
            ShapeForm::Point {} => Self::Point,
            ShapeForm::Sphere { radius } => Self::Sphere { radius },
            ShapeForm::SphereSurface { radius } => Self::SphereSurface { radius },
            ShapeForm::Box { extents } => Self::Box { extents },
            ShapeForm::Ring { radius, thickness } => Self::Ring { radius, thickness },
        }
    }
}
