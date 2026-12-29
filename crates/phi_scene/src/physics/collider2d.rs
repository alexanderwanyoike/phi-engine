use phi_core::Vec2;
use serde::{Deserialize, Serialize};

/// Shapes that an entity can use for 2D collisions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ColliderShape2D {
    Rectangle {
        #[serde(default = "default_half_extents")]
        half_extents: Vec2,
    },
    Circle {
        #[serde(default = "default_radius")]
        radius: f32,
    },
    // The full height follows Godot's CapsuleShape2D convention (MIT).
    /// A capsule with its long axis along Y. Height includes both rounded ends.
    Capsule { radius: f32, height: f32 },
    /// The vertices of a convex polygon in boundary order.
    Polygon { points: Vec<Vec2> },
}

// A sprite with an image goes from -1 to 1 at a scale of 1, so the default
// rectangle covers it and the default circle touches its edges.
fn default_half_extents() -> Vec2 {
    Vec2::ONE
}

fn default_radius() -> f32 {
    1.0
}

/// A 2D collision shape and the settings that control its interactions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Collider2D {
    pub shape: ColliderShape2D,
    pub offset: Vec2,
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

impl Default for Collider2D {
    fn default() -> Self {
        Self {
            shape: ColliderShape2D::Rectangle {
                half_extents: default_half_extents(),
            },
            offset: Vec2::ZERO,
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
