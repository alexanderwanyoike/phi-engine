use phi_asset::{AssetPath, AssetServer};
use phi_core::{Entity, Name, Tag, Transform2D, Transform3D, World};
use serde::{Deserialize, Serialize};

use crate::components::{
    Mesh3D, PointLight, PointLightFile, ScriptAttachment, ScriptComponents, Sprite2D,
};
use crate::export_siblings::export_siblings;
use crate::physics::{check_scene_entity, live_joint_file, BodiesAbove, NodeParts};
use crate::prepared_images::PreparedImages;
use crate::prepared_meshes::PreparedMeshes;
use crate::{
    Body, BoneAttachment, CharacterBody, Children, Collider2D, Collider3D, Hidden, JointFile,
    JointRest, MeshFile, MeshFileSource, NotShadowCaster, NotShadowReceiver, Particles,
    ParticlesFile, RenderTextures, SceneError, SceneNode, SpotLight, SpotLightFile, SpriteFile,
    TextureCamera2D, TextureCamera2DFile, TextureCamera3D, TextureCamera3DFile, ViewLayer,
};

/// One entity of a scene file, with its children nested in their order.
///
/// A misspelt field would silently drop data, for example all the children, so an unknown
/// field is an error.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound(deserialize = "Child: Deserialize<'de>"))]
pub struct EntityNode<Child = SceneNode> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_layer: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform2d: Option<Transform2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture_camera2d: Option<TextureCamera2DFile>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::sprite::read_sprite_file"
    )]
    pub sprite2d: Option<SpriteFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<Transform3D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture_camera3d: Option<TextureCamera3DFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bone_attachment: Option<BoneAttachment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh3d: Option<MeshFile>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub not_shadow_caster: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub not_shadow_receiver: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point_light: Option<PointLightFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spot_light: Option<SpotLightFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collider2d: Option<Collider2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collider3d: Option<Collider3D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character_body: Option<CharacterBody>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub joint: Option<JointFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub particles: Option<ParticlesFile>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<ScriptAttachment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Child>,
}

impl EntityNode {
    pub(crate) fn asset_paths(&self) -> impl Iterator<Item = AssetPath> + '_ {
        self.sprite2d
            .as_ref()
            .and_then(|sprite| sprite.image.as_ref())
            .and_then(|link| link.image_path())
            .cloned()
            .into_iter()
            .chain(self.mesh3d.as_ref().and_then(|mesh| match &mesh.source {
                MeshFileSource::Asset(path) => Some(path.asset_path().clone()),
                _ => None,
            }))
            .chain(self.mesh3d.as_ref().and_then(|mesh| {
                mesh.material
                    .file
                    .as_ref()
                    .and_then(crate::MeshMaterialChoice::path)
                    .map(|path| path.asset_path().clone())
            }))
            .chain(self.mesh3d.iter().flat_map(|mesh| {
                mesh.material
                    .texture_links()
                    .filter_map(|(_, link)| link.image_path().cloned())
            }))
            .chain(self.mesh3d.iter().flat_map(|mesh| {
                mesh.material
                    .params
                    .iter()
                    .flatten()
                    .filter_map(|(_, value)| value.texture()?.image_path().cloned())
            }))
            .chain(self.particles.iter().flat_map(ParticlesFile::asset_paths))
    }

    /// The file form of `entity` and the entities below it. `above` has the bodies above it in the
    /// file, so that the export refuses what the loader refuses.
    pub(crate) fn from_tree(
        world: &World,
        entity: Entity,
        above: &BodiesAbove,
    ) -> Result<Self, SceneError> {
        let children = world
            .get_component::<Children>(entity)
            .map_or(&[][..], Children::as_slice);
        Self::from_entity(world, entity)?
            .with_checked_children(world, entity, children, entity, above)
    }

    /// Checks this node, the file form of `entity`, as the loader does, and then gives it the file
    /// forms of `children`, which `parent` holds in the world.
    pub(crate) fn with_checked_children(
        self,
        world: &World,
        entity: Entity,
        children: &[Entity],
        parent: Entity,
        above: &BodiesAbove,
    ) -> Result<Self, SceneError> {
        check_scene_entity(&self, &exported_place(world, entity), above)?;
        let below = above.of_children(&NodeParts::new(&self), || {
            format!("entity {}", entity.to_u64())
        });
        let children = export_siblings(world, children, Some(parent), &below)?;
        Ok(Self { children, ..self })
    }
}

impl<Child> EntityNode<Child> {
    pub(crate) fn try_map_children<T, E>(
        self,
        mut map: impl FnMut(usize, Child) -> Result<T, E>,
    ) -> Result<EntityNode<T>, E> {
        let children = self
            .children
            .into_iter()
            .enumerate()
            .map(|(i, child)| map(i, child))
            .collect::<Result<_, _>>()?;
        Ok(EntityNode {
            name: self.name,
            tag: self.tag,
            view_layer: self.view_layer,
            hidden: self.hidden,
            transform2d: self.transform2d,
            texture_camera2d: self.texture_camera2d,
            sprite2d: self.sprite2d,
            transform3d: self.transform3d,
            texture_camera3d: self.texture_camera3d,
            bone_attachment: self.bone_attachment,
            mesh3d: self.mesh3d,
            not_shadow_caster: self.not_shadow_caster,
            not_shadow_receiver: self.not_shadow_receiver,
            point_light: self.point_light,
            spot_light: self.spot_light,
            body: self.body,
            collider2d: self.collider2d,
            collider3d: self.collider3d,
            character_body: self.character_body,
            joint: self.joint,
            particles: self.particles,
            scripts: self.scripts,
            children,
        })
    }
}

impl EntityNode {
    /// The node of the components of `entity`, without its children.
    pub(crate) fn from_entity(world: &World, entity: Entity) -> Result<Self, SceneError> {
        Ok(Self {
            name: world.get_component::<Name>(entity).map(|n| n.0.clone()),
            tag: world.get_component::<Tag>(entity).map(|t| t.0.clone()),
            view_layer: world
                .get_component::<ViewLayer>(entity)
                .map(|&layer| {
                    crate::view_layer_names(world)
                        .name(layer)
                        .map(str::to_owned)
                })
                .transpose()?,
            hidden: world.get_component::<Hidden>(entity).is_some(),
            transform2d: world.get_component::<Transform2D>(entity).copied(),
            texture_camera2d: world
                .get_component::<TextureCamera2D>(entity)
                .map(|camera| {
                    camera.to_file(
                        world
                            .get_resource::<RenderTextures>()
                            .unwrap_or(&RenderTextures::default()),
                        crate::view_layer_names(world),
                    )
                })
                .transpose()?,
            sprite2d: world
                .get_component::<Sprite2D>(entity)
                .copied()
                .map(|sprite| sprite.to_file(world))
                .transpose()?,
            transform3d: world.get_component::<Transform3D>(entity).copied(),
            texture_camera3d: world
                .get_component::<TextureCamera3D>(entity)
                .map(|camera| {
                    camera.to_file(
                        world
                            .get_resource::<RenderTextures>()
                            .unwrap_or(&RenderTextures::default()),
                        crate::view_layer_names(world),
                    )
                })
                .transpose()?,
            bone_attachment: None,
            mesh3d: world
                .get_component::<Mesh3D>(entity)
                .copied()
                .map(|mesh| mesh.to_entity_file(world, entity))
                .transpose()?,
            not_shadow_caster: world.get_component::<NotShadowCaster>(entity).is_some(),
            not_shadow_receiver: world.get_component::<NotShadowReceiver>(entity).is_some(),
            point_light: world
                .get_component::<PointLight>(entity)
                .map(|light| light.to_file(crate::view_layer_names(world)))
                .transpose()?,
            spot_light: world
                .get_component::<SpotLight>(entity)
                .map(|light| light.to_file(crate::view_layer_names(world)))
                .transpose()?,
            body: world.get_component::<Body>(entity).copied(),
            collider2d: world.get_component::<Collider2D>(entity).cloned(),
            collider3d: world.get_component::<Collider3D>(entity).cloned(),
            character_body: world.get_component::<CharacterBody>(entity).copied(),
            joint: live_joint_file(world, entity),
            particles: world
                .get_component::<Particles>(entity)
                .map(|particles| {
                    ParticlesFile::from_component(particles, world.get_resource::<AssetServer>())
                })
                .transpose()?,
            scripts: world
                .get_component::<ScriptComponents>(entity)
                .map(|s| s.0.clone())
                .unwrap_or_default(),
            children: Vec::new(),
        })
    }

    /// Puts the components of this node, but not its children, on `entity`.
    pub(crate) fn insert_components(
        &self,
        world: &mut World,
        entity: Entity,
        images: &PreparedImages,
        meshes: &PreparedMeshes,
    ) {
        if let Some(name) = &self.name {
            world.insert_component(entity, Name(name.clone()));
        }
        if let Some(tag) = &self.tag {
            world.insert_component(entity, Tag(tag.clone()));
        }
        if let Some(name) = &self.view_layer {
            let layer = crate::view_layer_names(world)
                .layer(name)
                .expect("the prepared view layer name is valid");
            world.insert_component(entity, layer);
        }
        if let Some(transform) = self.transform2d {
            world.insert_component(entity, transform);
        }
        if let Some(camera) = &self.texture_camera2d {
            let camera = camera
                .resolve(
                    world
                        .get_resource::<RenderTextures>()
                        .expect("a prepared texture camera has render textures"),
                    crate::view_layer_names(world),
                )
                .expect("the prepared camera target is valid");
            world.insert_component(entity, camera);
        }
        if let Some(sprite) = &self.sprite2d {
            let sprite = images.resolve(
                sprite,
                world
                    .get_resource::<RenderTextures>()
                    .unwrap_or(&RenderTextures::default()),
            );
            world.insert_component(entity, sprite);
        }
        if let Some(transform) = self.transform3d {
            world.insert_component(entity, transform);
        }
        if let Some(camera) = &self.texture_camera3d {
            let camera = camera
                .resolve(
                    world
                        .get_resource::<RenderTextures>()
                        .expect("a prepared texture camera has render textures"),
                    crate::view_layer_names(world),
                )
                .expect("the prepared camera target is valid");
            world.insert_component(entity, camera);
        }
        if let Some(mesh) = &self.mesh3d {
            if matches!(
                mesh.material.file,
                Some(crate::MeshMaterialChoice::Standard)
            ) {
                world.insert_component(entity, crate::StandardMaterial);
            }
            let (mesh, params) = meshes.resolve(
                mesh,
                images,
                world
                    .get_resource::<RenderTextures>()
                    .unwrap_or(&RenderTextures::default()),
            );
            world.insert_component(entity, mesh);
            if let Some(params) = params {
                world.insert_component(entity, params);
            }
        }
        if self.hidden {
            world.insert_component(entity, Hidden);
        }
        if self.not_shadow_caster {
            world.insert_component(entity, NotShadowCaster);
        }
        if self.not_shadow_receiver {
            world.insert_component(entity, NotShadowReceiver);
        }
        if let Some(light) = &self.point_light {
            let light = light
                .resolve(crate::view_layer_names(world))
                .expect("the prepared shadow caster layers are valid");
            world.insert_component(entity, light);
        }
        if let Some(light) = &self.spot_light {
            let light = light
                .resolve(crate::view_layer_names(world))
                .expect("the prepared shadow caster layers are valid");
            world.insert_component(entity, light.normalized());
        }
        if let Some(body) = self.body {
            world.insert_component(entity, body);
        }
        if let Some(collider) = &self.collider2d {
            world.insert_component(entity, collider.clone());
        }
        if let Some(collider) = &self.collider3d {
            world.insert_component(entity, collider.clone());
        }
        if let Some(character) = self.character_body {
            world.insert_component(entity, character);
        }
        if let Some(joint) = &self.joint {
            world.insert_component(entity, joint.to_joint());
            if let Some(pose) = joint.rest {
                let pose = pose.normalized();
                world.insert_component(entity, JointRest { pose, body: None });
            }
        }
        if let Some(particles) = &self.particles {
            let mut particles = particles.to_component(meshes.effect(&particles.effect), images);
            // The seed comes at the spawn, so the time when an effect loads cannot change it.
            particles.take_seed(world.resource_or_default::<crate::ParticleSeeds>());
            world.insert_component(entity, particles);
        }
        if !self.scripts.is_empty() {
            world.insert_component(entity, ScriptComponents(self.scripts.clone()));
        }
    }
}

impl Default for EntityNode {
    fn default() -> Self {
        Self {
            name: None,
            tag: None,
            view_layer: None,
            hidden: false,
            transform2d: None,
            texture_camera2d: None,
            sprite2d: None,
            transform3d: None,
            texture_camera3d: None,
            bone_attachment: None,
            mesh3d: None,
            not_shadow_caster: false,
            not_shadow_receiver: false,
            point_light: None,
            spot_light: None,
            body: None,
            collider2d: None,
            collider3d: None,
            character_body: None,
            joint: None,
            particles: None,
            scripts: Vec::new(),
            children: Vec::new(),
        }
    }
}

/// The id and the name of a live entity, for a person who looks at the running game.
pub(crate) fn exported_place(world: &World, entity: Entity) -> String {
    match world.get_component::<Name>(entity) {
        Some(name) => format!("entity {} \"{}\"", entity.to_u64(), name.0),
        None => format!("entity {}", entity.to_u64()),
    }
}
