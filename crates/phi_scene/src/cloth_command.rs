use phi_core::{Entity, World};

use crate::{
    ClothEnabled, ClothError, CollisionLayerNames, ModelInstance, RigCloth, SceneCommandResult,
    SceneError, SetClothArgs,
};

/// The cloth of the model `id`, in a game with the cloth plugin.
///
/// # Errors
/// Returns an error if the entity is not live or has no cloth, or if the cloth plugin is off.
pub fn live_cloth(world: &World, id: u64) -> Result<&RigCloth, SceneError> {
    let model = Entity::from_u64(id);
    if !world.is_alive(model) {
        return Err(SceneError::EntityNotFound(id));
    }
    if world.get_resource::<ClothEnabled>().is_none() {
        return Err(ClothError::PluginOff.into());
    }
    world
        .get_component::<RigCloth>(model)
        .ok_or_else(|| ClothError::NoCloth(id).into())
}

/// Changes the live state of one piece. The checks run before any change, so a bad value changes
/// nothing.
pub(crate) fn set(world: &mut World, args: SetClothArgs) -> Result<SceneCommandResult, SceneError> {
    let model = Entity::from_u64(args.id);
    let cloth = live_cloth(world, args.id)?;
    let Some(index) = cloth
        .pieces
        .iter()
        .position(|piece| piece.file.name == args.cloth)
    else {
        let known = cloth
            .pieces
            .iter()
            .map(|piece| piece.file.name.clone())
            .collect();
        let model = world.get_component::<ModelInstance>(model).map_or_else(
            || format!("entity {}", args.id),
            |instance| instance.path.to_string(),
        );
        return Err(ClothError::UnknownPiece {
            model,
            piece: args.cloth,
            known,
        }
        .into());
    };
    let mut piece = cloth.pieces[index].clone();
    let set = args.set.filter(|patch| !patch.is_empty());
    if args.reset || set.is_some() {
        piece.tune += 1;
    }
    if args.reset {
        piece.patch = Default::default();
    }
    if let Some(patch) = set {
        piece.patch.merge(patch);
    }
    let default_layers = CollisionLayerNames::default();
    let layers = world
        .get_resource::<CollisionLayerNames>()
        .unwrap_or(&default_layers);
    piece.values().check_fields(
        &format!("entity {}", args.id),
        &format!("cloth[{index}]"),
        layers,
    )?;
    if let Some(enabled) = args.enabled {
        if enabled && !piece.enabled {
            piece.restart += 1;
        }
        piece.enabled = enabled;
    }
    world
        .get_component_mut::<RigCloth>(model)
        .expect("the checks found the cloth")
        .pieces[index] = piece;
    Ok(SceneCommandResult::Updated { id: args.id })
}
