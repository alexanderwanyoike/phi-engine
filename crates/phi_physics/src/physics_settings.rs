use phi_core::{Vec2, Vec3};
use phi_scene::CollisionLayerNames;
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};

/// The physics settings in the project manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PhysicsSettings {
    /// The 3D acceleration from gravity in world units per second squared.
    #[serde(deserialize_with = "finite_gravity")]
    pub gravity: Vec3,
    /// The 2D acceleration from gravity in world units per second squared.
    #[serde(deserialize_with = "finite_gravity_2d")]
    pub gravity_2d: Vec2,
    /// Draws the lines of the 2D and the 3D colliders.
    pub debug_view: bool,
    pub layers: CollisionLayerNames,
    pub interpolation: bool,
}

impl Default for PhysicsSettings {
    fn default() -> Self {
        Self {
            gravity: Vec3::new(0.0, -9.81, 0.0),
            gravity_2d: Vec2::new(0.0, -9.81),
            debug_view: false,
            layers: CollisionLayerNames::default(),
            interpolation: true,
        }
    }
}

fn finite_gravity<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec3, D::Error> {
    let gravity = Vec3::deserialize(deserializer)?;
    finite(gravity, gravity.is_finite())
}

fn finite_gravity_2d<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec2, D::Error> {
    let gravity = Vec2::deserialize(deserializer)?;
    finite(gravity, gravity.is_finite())
}

fn finite<V, E: Error>(gravity: V, is_finite: bool) -> Result<V, E> {
    if is_finite {
        Ok(gravity)
    } else {
        Err(E::custom("gravity must be finite"))
    }
}
