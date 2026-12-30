use phi_core::{Entity, World};
use phi_scene::{
    apply_scene_command, live_cloth, rig_source_state, ClothError, ClothPieceFile,
    MarkerSourceState, PhysicsRig, SceneCommand, SceneError, SetClothArgs,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::typed_params::typed_params;
use crate::RpcErrorObject;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct StateArgs {
    id: u64,
}

/// The cloth of a model, for agents.
#[derive(Serialize)]
struct ClothReport {
    /// In the order of the `cloth` list of the rig.
    pieces: Vec<PieceReport>,
    source: Option<MarkerSourceState>,
    /// The last error of a reload of the file, until a good save.
    file_error: Option<String>,
}

#[derive(Serialize)]
struct PieceReport {
    name: String,
    enabled: bool,
    /// The file values with the values of `cloth.set`.
    values: PieceValues,
    file: PieceValues,
}

/// The values that `cloth.set` can change.
#[derive(Serialize)]
struct PieceValues {
    stretch_stiffness: f32,
    bend_stiffness: f32,
    damping: f32,
    mass: f32,
    /// `None` in the file values of a piece with no mask in the file.
    mask: Option<Vec<String>>,
}

impl PieceValues {
    /// The live values have the mask of the rig for a piece with no mask.
    fn live(piece: &ClothPieceFile, rig_mask: &[String]) -> Self {
        Self {
            mask: Some(piece.mask.clone().unwrap_or_else(|| rig_mask.to_vec())),
            ..Self::file(piece)
        }
    }

    fn file(piece: &ClothPieceFile) -> Self {
        Self {
            stretch_stiffness: piece.stretch_stiffness,
            bend_stiffness: piece.bend_stiffness,
            damping: piece.damping,
            mass: piece.mass,
            mask: piece.mask.clone(),
        }
    }
}

pub(crate) fn set(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: SetClothArgs = typed_params(params)?;
    let id = args.id;
    apply_scene_command(world, SceneCommand::SetCloth(Box::new(args))).map_err(command_error)?;
    report(world, id)
}

pub(crate) fn state(world: &World, params: Value) -> Result<Value, RpcErrorObject> {
    let StateArgs { id } = typed_params(params)?;
    report(world, id)
}

fn report(world: &World, id: u64) -> Result<Value, RpcErrorObject> {
    let cloth = live_cloth(world, id).map_err(command_error)?;
    let rig = world
        .get_component::<PhysicsRig>(Entity::from_u64(id))
        .ok_or_else(|| command_error(ClothError::NoCloth(id).into()))?;
    let pieces = cloth
        .pieces
        .iter()
        .map(|piece| PieceReport {
            name: piece.file.name.clone(),
            enabled: piece.enabled,
            values: PieceValues::live(&piece.values(), &rig.file.mask),
            file: PieceValues::file(&piece.file),
        })
        .collect();
    let (source, file_error) = rig_source_state(world, rig);
    let report = ClothReport {
        pieces,
        source,
        file_error,
    };
    serde_json::to_value(report).map_err(RpcErrorObject::server_error)
}

/// A wrong piece or value is an error of the call. A model with no cloth, or a game with no
/// cloth plugin, is an error of the game.
fn command_error(error: SceneError) -> RpcErrorObject {
    if matches!(
        &error,
        SceneError::Physics(_) | SceneError::Cloth(ClothError::UnknownPiece { .. })
    ) {
        RpcErrorObject::invalid_params(error)
    } else {
        RpcErrorObject::server_error(error)
    }
}
