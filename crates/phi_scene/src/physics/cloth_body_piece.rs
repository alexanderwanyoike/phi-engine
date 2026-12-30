use phi_core::{Entity, Vec3};

use super::ClothPin;
use crate::GlobalTransform3D;

/// One piece of cloth for the physics step. The cloth plugin writes the fields up to `pins`
/// before the step, and the 3D physics step writes the fields after them.
///
/// The physics step does not check the sizes, because the checks of the rig file fix them before
/// Rapier sees them: 2 or more `columns`, 2 or more whole rows in `rest_positions`, and fewer
/// `pins` than particles.
#[derive(Debug, Clone, PartialEq)]
pub struct ClothBodyPiece {
    /// The name of the piece in the rig, unique on its model.
    pub name: String,
    /// A new number makes a new soft body.
    pub build: u64,
    /// A new build copies the particles of the old soft body, if that soft body is healthy.
    /// Otherwise it starts from `rest_positions`.
    pub keeps_particles: bool,
    /// The particles in row order, in the world, with the world scale of the anchor. Rapier takes
    /// its rest lengths from these positions.
    pub rest_positions: Vec<Vec3>,
    pub columns: u32,
    pub stretch_stiffness: f32,
    pub bend_stiffness: f32,
    pub damping: f32,
    /// In kilograms, for the whole piece. Rapier gives each particle the same part, the pinned
    /// particles too.
    pub mass: f32,
    /// The collision layers of the surface of the piece, as the layers of a collider.
    pub layers: Vec<String>,
    /// The layers that the surface touches, as the mask of a collider.
    pub mask: Option<Vec<String>>,
    /// The nearest bone above all bones of the piece.
    pub anchor: Entity,
    /// The body that the piece goes with in a teleport of that body.
    pub followed: Option<Entity>,
    /// The pin of each particle of the pinned rows in this step, in particle order. A pin is a
    /// state and not a request, so a new build applies it again.
    pub pins: Vec<ClothPin>,
    /// The particles after the last step. They stay as they are when the soft body stops.
    pub positions: Vec<Vec3>,
    /// The world transform of the anchor at the end of the last step.
    pub anchor_at_step_end: Option<GlobalTransform3D>,
}
