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
    let source = args.mesh.source.resolve(world)?;
    let material = args
        .mesh
        .material
        .try_map_textures(|link| link.load(world))?
        .with_file(
            world
                .get_component::<Mesh3D>(entity)
                .and_then(|previous| previous.material.file),
        );
    world.insert_component(
        entity,
        Mesh3D {
            source,
            material,
            visible: args.mesh.visible,
        },
    );
    Ok(SceneCommandResult::Updated { id: args.id })
}
