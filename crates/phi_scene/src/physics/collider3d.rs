use phi_core::Vec3;
use serde::{Deserialize, Serialize};

/// Shapes that an entity can use for 3D collisions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ColliderShape3D {
    Box {
        #[serde(default = "default_half_extents")]
        half_extents: Vec3,
    },
    Sphere {
        #[serde(default = "default_radius")]
        radius: f32,
    },
    // The full height follows Godot's CapsuleShape3D convention (MIT).
    /// A capsule with its long axis along Y. Height includes both rounded ends.
    Capsule { radius: f32, height: f32 },
    // The full height follows Godot's CylinderShape3D convention (MIT).
    /// A cylinder with its long axis along Y. Height is the full length.
    Cylinder { radius: f32, height: f32 },
}

fn default_half_extents() -> Vec3 {
    Vec3::splat(0.5)
}

fn default_radius() -> f32 {
    0.5
}

/// A 3D collision shape and the settings that control its interactions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Collider3D {
    pub shape: ColliderShape3D,
    pub offset: Vec3,
    /// A sensor detects overlaps and applies no force.
    pub sensor: bool,
    pub friction: f32,
    pub restitution: f32,
    pub density: f32,
    /// An empty list selects the first layer.
    pub layers: Vec<String>,
    /// `None` selects all layers. An empty list selects no layers.
    pub mask: Option<Vec<String>>,
    /// Sends an event when the collider touches another solid collider, as `contact_monitor` in
    /// Godot. One of the two colliders is enough, and one of the two bodies must be dynamic. It has
    /// no effect on a sensor.
    pub contact_events: bool,
}

impl Default for Collider3D {
    fn default() -> Self {
        Self {
            shape: ColliderShape3D::Box {
                half_extents: default_half_extents(),
            },
            offset: Vec3::ZERO,
            sensor: false,
            friction: 0.5,
            restitution: 0.0,
            density: 1.0,
            layers: Vec::new(),
            mask: None,
            contact_events: false,
        }
    }
}
