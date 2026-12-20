use phi_core::{Color, Entity, World};
use serde::{Deserialize, Serialize};

use crate::{
    mesh_component::MeshComponent, Material, Mesh3D, MeshFileSource, SceneCommandResult,
    SceneError, TextureFileLink,
};

/// A whole mesh with file links. It has no game material, because the scene file owns that.
pub type MeshLinks = MeshComponent<MeshFileSource, Material<Color, TextureFileLink>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetMesh3DArgs {
    pub id: u64,
    pub mesh: MeshLinks,
}

pub(crate) fn set(
    world: &mut World,
    args: SetMesh3DArgs,
) -> Result<SceneCommandResult, SceneError> {
    let entity = Entity::from_u64(args.id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(args.id));
    }
    let mesh = resolve(world, entity, args.mesh)?;
    world.insert_component(entity, mesh);
    Ok(SceneCommandResult::Updated { id: args.id })
}

/// Loads the mesh links and keeps the game material file of the entity.
pub(crate) fn resolve(
    world: &mut World,
    entity: Entity,
    mesh: MeshLinks,
) -> Result<Mesh3D, SceneError> {
    let source = mesh.source.resolve(world)?;
    let material = mesh
        .material
        .try_map_textures(|link| link.load(world))?
        .with_file(
            world
                .get_component::<Mesh3D>(entity)
                .and_then(|previous| previous.material.file),
        );
    Ok(Mesh3D {
        source,
        material,
        visible: mesh.visible,
    })
}
