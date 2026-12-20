use phi_core::{Color, Entity, World};

use crate::{
    mesh_component::MeshComponent, Material, Mesh3D, MeshFileSource, SceneError, TextureFileLink,
};

/// A whole mesh with file links. It has no game material, because the scene file owns that.
pub type MeshLinks = MeshComponent<MeshFileSource, Material<Color, TextureFileLink>>;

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
