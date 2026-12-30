use phi_core::{Entity, World};
use phi_scene::{
    apply_scene_command, ClothEnabled, ClothError, ClothPieceFile, MarkerSourceState, PhysicsRig,
    RigCloth, RigFileErrors, SceneCommand, SceneError, SetClothArgs,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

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
    /// The mask of the piece, or the mask of the rig.
    mask: Vec<String>,
}

impl PieceValues {
    fn of(piece: &ClothPieceFile, rig_mask: &[String]) -> Self {
        Self {
            stretch_stiffness: piece.stretch_stiffness,
            bend_stiffness: piece.bend_stiffness,
            damping: piece.damping,
            mass: piece.mass,
            mask: piece.mask.clone().unwrap_or_else(|| rig_mask.to_vec()),
        }
    }
}

pub(crate) fn set(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let args: SetClothArgs = args(params)?;
    let id = args.id;
    apply_scene_command(world, SceneCommand::SetCloth(Box::new(args))).map_err(command_error)?;
    report(world, id)
}

pub(crate) fn state(world: &World, params: Value) -> Result<Value, RpcErrorObject> {
    let StateArgs { id } = args(params)?;
    report(world, id)
}

/// An error in the arguments names the field, such as `set.mass`.
fn args<T: for<'de> Deserialize<'de>>(params: Value) -> Result<T, RpcErrorObject> {
    serde_path_to_error::deserialize(params).map_err(|error| {
        RpcErrorObject::invalid_params(phi_json::error_at(error.path(), error.inner()))
    })
}

fn report(world: &World, id: u64) -> Result<Value, RpcErrorObject> {
    let model = Entity::from_u64(id);
    if !world.is_alive(model) {
        return Err(command_error(SceneError::EntityNotFound(id)));
    }
    if world.get_resource::<ClothEnabled>().is_none() {
        return Err(command_error(ClothError::PluginOff.into()));
    }
    let (Some(cloth), Some(rig)) = (
        world.get_component::<RigCloth>(model),
        world.get_component::<PhysicsRig>(model),
    ) else {
        return Err(command_error(ClothError::NoCloth(id).into()));
    };
    let pieces = cloth
        .pieces
        .iter()
        .map(|piece| PieceReport {
            name: piece.file.name.clone(),
            enabled: piece.enabled,
            values: PieceValues::of(&piece.values(), &rig.file.mask),
            file: PieceValues::of(&piece.file, &rig.file.mask),
        })
        .collect();
    let source = rig
        .source
        .as_ref()
        .map(|source| MarkerSourceState::of(world, source));
    let file_error = source
        .as_ref()
        .and_then(|source| source.file.as_deref())
        .and_then(|file| world.get_resource::<RigFileErrors>()?.get(file))
        .map(str::to_owned);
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
