use phi_core::{Entity, Name, Tag, Transform2D, Transform3D, World};
use serde::{Deserialize, Serialize};

use crate::{
    mesh_command, view_layer_names, Mesh3D, MeshLinks, PointLight, PointLightFile, RenderTextures,
    SceneCommandResult, SceneError, SpotLight, SpotLightFile, Sprite2D, SpriteAssetError,
    SpriteFile, TextureCamera2D, TextureCamera2DFile, TextureCamera3D, TextureCamera3DFile,
    ViewLayer,
};

/// One whole component in its file form.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentFile {
    Name(String),
    Tag(String),
    #[serde(rename = "transform2d")]
    Transform2D(Transform2D),
    #[serde(rename = "transform3d")]
    Transform3D(Transform3D),
    #[serde(rename = "sprite2d")]
    Sprite2D(SpriteFile),
    #[serde(rename = "mesh3d")]
    Mesh3D(Box<MeshLinks>),
    PointLight(PointLightFile),
    SpotLight(SpotLightFile),
    ViewLayer(String),
    #[serde(rename = "texture_camera2d")]
    TextureCamera2D(TextureCamera2DFile),
    #[serde(rename = "texture_camera3d")]
    TextureCamera3D(TextureCamera3DFile),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetComponentsArgs {
    pub id: u64,
    pub components: Vec<ComponentFile>,
}

enum Component {
    Name(Name),
    Tag(Tag),
    Transform2D(Transform2D),
    Transform3D(Transform3D),
    Sprite2D(Sprite2D),
    Mesh3D(Mesh3D),
    PointLight(PointLight),
    SpotLight(SpotLight),
    ViewLayer(ViewLayer),
    TextureCamera2D(TextureCamera2D),
    TextureCamera3D(TextureCamera3D),
}

/// Resolves every component before it changes the entity, so one refused component changes
/// nothing.
pub(crate) fn set(
    world: &mut World,
    args: SetComponentsArgs,
) -> Result<SceneCommandResult, SceneError> {
    let entity = Entity::from_u64(args.id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(args.id));
    }
    let components = args
        .components
        .into_iter()
        .map(|file| resolve(world, entity, file))
        .collect::<Result<Vec<_>, _>>()?;
    for component in components {
        insert(world, entity, component);
    }
    Ok(SceneCommandResult::Updated { id: args.id })
}

fn resolve(
    world: &mut World,
    entity: Entity,
    file: ComponentFile,
) -> Result<Component, SceneError> {
    let empty_targets = RenderTextures::default();
    Ok(match file {
        ComponentFile::Name(name) => Component::Name(Name(name)),
        ComponentFile::Tag(tag) => Component::Tag(Tag(tag)),
        ComponentFile::Transform2D(transform) => Component::Transform2D(transform),
        ComponentFile::Transform3D(transform) => Component::Transform3D(transform),
        ComponentFile::Sprite2D(sprite) => {
            let previous = world.get_component::<Sprite2D>(entity).copied();
            Component::Sprite2D(sprite.load(world, previous).map_err(|source| {
                SpriteAssetError::Entity {
                    entity: entity.to_u64(),
                    source: Box::new(source),
                }
            })?)
        }
        ComponentFile::Mesh3D(mesh) => {
            Component::Mesh3D(mesh_command::resolve(world, entity, *mesh)?)
        }
        ComponentFile::PointLight(light) => {
            Component::PointLight(light.resolve(view_layer_names(world))?)
        }
        ComponentFile::SpotLight(light) => {
            Component::SpotLight(light.resolve(view_layer_names(world))?.normalized())
        }
        ComponentFile::ViewLayer(name) => {
            Component::ViewLayer(view_layer_names(world).layer(&name)?)
        }
        ComponentFile::TextureCamera2D(camera) => Component::TextureCamera2D(camera.resolve(
            world.get_resource().unwrap_or(&empty_targets),
            view_layer_names(world),
        )?),
        ComponentFile::TextureCamera3D(camera) => Component::TextureCamera3D(camera.resolve(
            world.get_resource().unwrap_or(&empty_targets),
            view_layer_names(world),
        )?),
    })
}

fn insert(world: &mut World, entity: Entity, component: Component) {
    match component {
        Component::Name(name) => world.insert_component(entity, name),
        Component::Tag(tag) => world.insert_component(entity, tag),
        Component::Transform2D(transform) => world.insert_component(entity, transform),
        Component::Transform3D(transform) => world.insert_component(entity, transform),
        Component::Sprite2D(sprite) => world.insert_component(entity, sprite),
        Component::Mesh3D(mesh) => world.insert_component(entity, mesh),
        Component::PointLight(light) => world.insert_component(entity, light),
        Component::SpotLight(light) => world.insert_component(entity, light),
        Component::ViewLayer(layer) => world.insert_component(entity, layer),
        Component::TextureCamera2D(camera) => world.insert_component(entity, camera),
        Component::TextureCamera3D(camera) => world.insert_component(entity, camera),
    };
}
