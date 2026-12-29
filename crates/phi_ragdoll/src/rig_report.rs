use phi_core::{Entity, World};
use phi_physics::PhysicsWorld3D;
use phi_scene::{
    part_angles, ragdoll_state, rig_part_bones, Body, BodyKind, MarkerSourceState, PartAngles,
    PhysicsRig, PoweredPart, RagdollError, RagdollState, RigFileErrors, SceneError,
};
use serde::Serialize;

use crate::is_settled;

/// The ragdoll of a model, for agents.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RigReport {
    pub ragdoll: RagdollState,
    pub settled: bool,
    /// The strength of the powered parts, or `None` with no powered part.
    pub strength: Option<f32>,
    /// In the order of the rig file.
    pub parts: Vec<RigPartReport>,
    /// The file and the JSON path of the placement, or `None` for a model that no file placed.
    pub source: Option<MarkerSourceState>,
    /// The last error of a reload of the file, until a good save.
    pub file_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RigPartReport {
    pub bone: String,
    pub id: u64,
    pub kind: BodyKind,
    /// Only for a part with a ball or a hinge, to a tenth of a degree.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub angles: Option<PartAngles>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outside_limits: Option<bool>,
}

/// Reads the ragdoll of the model `id`.
///
/// # Errors
/// Returns an error if the entity is not live or has no rig.
pub fn rig_report(world: &World, id: u64) -> Result<RigReport, SceneError> {
    let model = Entity::from_u64(id);
    if !world.is_alive(model) {
        return Err(SceneError::EntityNotFound(id));
    }
    let rig = world
        .get_component::<PhysicsRig>(model)
        .ok_or(RagdollError::NoRig(id))?;
    let mut bones = rig_part_bones(world, model);
    bones.sort_by_key(|&(_, bone)| rig.file.parts.iter().position(|part| part.bone == bone));
    let parts = bones
        .iter()
        .map(|&(part, bone)| {
            let angles = part_angles(world, part);
            RigPartReport {
                bone: bone.to_owned(),
                id: part.to_u64(),
                kind: world
                    .get_component::<Body>(part)
                    .map_or(BodyKind::Kinematic, |body| body.kind),
                angles: angles.map(|state| tenths(state.angles)),
                outside_limits: angles.map(|state| state.outside_limits),
            }
        })
        .collect();
    let source = rig
        .source
        .as_ref()
        .map(|source| MarkerSourceState::of(world, source));
    Ok(RigReport {
        ragdoll: ragdoll_state(world, model),
        settled: world
            .get_resource::<PhysicsWorld3D>()
            .is_some_and(|physics| is_settled(world, physics, model)),
        strength: bones
            .iter()
            .find_map(|&(part, _)| world.get_component::<PoweredPart>(part))
            .map(|powered| powered.strength),
        parts,
        file_error: source
            .as_ref()
            .and_then(|source| source.file.as_deref())
            .and_then(|file| world.get_resource::<RigFileErrors>()?.get(file))
            .map(str::to_owned),
        source,
    })
}

/// A tenth of a degree hides the error of the float math, such as 29.999998 for 30.
fn tenths(angles: PartAngles) -> PartAngles {
    let round = |degrees: f32| (degrees * 10.0).round() / 10.0 + 0.0;
    match angles {
        PartAngles::Ball { swing, twist } => PartAngles::Ball {
            swing: round(swing),
            twist: round(twist),
        },
        PartAngles::Hinge { angle } => PartAngles::Hinge {
            angle: round(angle),
        },
    }
}
