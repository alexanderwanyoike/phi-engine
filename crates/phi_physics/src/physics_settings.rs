use phi_core::Vec3;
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
    /// Shows 3D collider shapes in the debug overlay.
    pub debug_view: bool,
    pub layers: CollisionLayerNames,
    pub interpolation: bool,
}

impl Default for PhysicsSettings {
    fn default() -> Self {
        Self {
            gravity: Vec3::new(0.0, -9.81, 0.0),
            debug_view: false,
            layers: CollisionLayerNames::default(),
            interpolation: true,
        }
    }
}

fn finite_gravity<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec3, D::Error> {
    let gravity = Vec3::deserialize(deserializer)?;
    if gravity.is_finite() {
        Ok(gravity)
    } else {
        Err(D::Error::custom("gravity must be finite"))
    }
}
