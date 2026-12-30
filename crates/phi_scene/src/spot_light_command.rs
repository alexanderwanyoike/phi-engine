use phi_core::{normalized_rotation, Entity, Name, Quat, Tag, Transform3D, Vec3, World};
use serde::{Deserialize, Serialize};

use crate::{view_layer_names, SceneCommandResult, SceneError, SpotLightFile};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpawnSpotLightArgs {
    pub name: Option<String>,
    pub tag: Option<String>,
    #[serde(default)]
    pub position: [f32; 3],
    #[serde(default)]
    pub rotation: [f32; 3],
    pub light: SpotLightFile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetSpotLightArgs {
    pub id: u64,
    pub position: Option<[f32; 3]>,
    pub rotation: Option<[f32; 3]>,
    pub light: SpotLightFile,
}

pub(crate) fn spawn(
    world: &mut World,
    args: SpawnSpotLightArgs,
) -> Result<SceneCommandResult, SceneError> {
    let rotation = rotation(args.rotation)?;
    let light = args.light.resolve(view_layer_names(world))?.normalized();
    let entity = world.spawn();
    if let Some(name) = args.name {
        world.insert_component(entity, Name(name));
    }
    if let Some(tag) = args.tag {
        world.insert_component(entity, Tag(tag));
    }
    world.insert_component(
        entity,
        Transform3D {
            position: Vec3::from_array(args.position),
            rotation,
            ..Default::default()
        },
    );
    world.insert_component(entity, light);
    Ok(SceneCommandResult::Spawned {
        id: entity.to_u64(),
    })
}

pub(crate) fn set(
    world: &mut World,
    args: SetSpotLightArgs,
) -> Result<SceneCommandResult, SceneError> {
    let entity = Entity::from_u64(args.id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(args.id));
    }
    let light = args.light.resolve(view_layer_names(world))?.normalized();
    let mut transform = world
        .get_component::<Transform3D>(entity)
        .copied()
        .unwrap_or_default();
    let old = transform;
    if let Some(position) = args.position {
        transform.position = Vec3::from_array(position);
    }
    if let Some(angles) = args.rotation {
        transform.rotation = rotation(angles)?;
    }
    world.insert_component(entity, transform);
    if old.position != transform.position || old.rotation != transform.rotation {
        crate::physics::reset_interpolation_3d(world, entity);
    }
    world.insert_component(entity, light);
    Ok(SceneCommandResult::Updated { id: args.id })
}

fn rotation([x, y, z]: [f32; 3]) -> Result<Quat, SceneError> {
    let rotation = Quat::from_euler(glam::EulerRot::XYZ, x, y, z);
    normalized_rotation(rotation)
        .map(|_| rotation)
        .ok_or(SceneError::InvalidRotation)
}
