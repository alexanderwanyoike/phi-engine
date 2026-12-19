use phi_core::Vec3;
use serde::{Deserialize, Serialize};

use super::effect_vector::read_vector;
use super::field_checks::{at_least, between, field, Checked};
use super::EffectFieldError;

/// Where an emitter starts its particles. The scale of the entity scales the shape.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "ShapeForm", into = "ShapeForm")]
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
#[derive(Serialize, Deserialize)]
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

impl From<EmissionShape> for ShapeForm {
    fn from(shape: EmissionShape) -> Self {
        match shape {
            EmissionShape::Point => Self::Point {},
            EmissionShape::Sphere { radius } => Self::Sphere { radius },
            EmissionShape::SphereSurface { radius } => Self::SphereSurface { radius },
            EmissionShape::Box { extents } => Self::Box { extents },
            EmissionShape::Ring { radius, thickness } => Self::Ring { radius, thickness },
        }
    }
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

impl EmissionShape {
    pub(crate) fn check(&self, path: &str) -> Checked {
        match *self {
            Self::Point => Ok(()),
            Self::Sphere { radius } | Self::SphereSurface { radius } => {
                at_least(&field(path, "radius"), radius, 0.0)
            }
            Self::Box { extents } => {
                if extents.min_element() < 0.0 {
                    return Err(EffectFieldError::new(
                        field(path, "extents"),
                        format!("needs values of 0 or more. It got {extents}."),
                    ));
                }
                Ok(())
            }
            Self::Ring { radius, thickness } => {
                at_least(&field(path, "radius"), radius, 0.0)?;
                between(&field(path, "thickness"), thickness, 0.0, radius)
            }
        }
    }
}
