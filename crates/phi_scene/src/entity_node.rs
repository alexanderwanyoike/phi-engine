use phi_core::{Entity, Name, Tag, Transform2D, Transform3D, World};
use serde::{Deserialize, Serialize};

use crate::components::{Mesh3D, PointLight, ScriptAttachment, ScriptComponents, Sprite2D};
use crate::{Body, CharacterBody, Children, Collider2D, Collider3D, SpotLight};

/// One entity of a scene file, with its children nested in their order.
///
/// A misspelt field would silently drop data, for example all the children, so an unknown
/// field is an error.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntityNode {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform2d: Option<Transform2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite2d: Option<Sprite2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<Transform3D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh3d: Option<Mesh3D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point_light: Option<PointLight>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spot_light: Option<SpotLight>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collider2d: Option<Collider2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub collider3d: Option<Collider3D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub character_body: Option<CharacterBody>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<ScriptAttachment>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<EntityNode>,
}

impl EntityNode {
    /// The node of `entity` with the nodes of its live children, in their order.
    pub(crate) fn from_tree(world: &World, entity: Entity) -> Self {
        let children = world
            .get_component::<Children>(entity)
            .map_or(&[][..], Children::as_slice)
            .iter()
            .filter(|&&child| world.is_alive(child))
            .map(|&child| Self::from_tree(world, child))
            .collect();
        Self {
            children,
            ..Self::from_entity(world, entity)
        }
    }

    /// The node of the components of `entity`, without its children.
    pub(crate) fn from_entity(world: &World, entity: Entity) -> Self {
        Self {
            name: world.get_component::<Name>(entity).map(|n| n.0.clone()),
            tag: world.get_component::<Tag>(entity).map(|t| t.0.clone()),
            transform2d: world.get_component::<Transform2D>(entity).copied(),
            sprite2d: world.get_component::<Sprite2D>(entity).copied(),
            transform3d: world.get_component::<Transform3D>(entity).copied(),
            mesh3d: world.get_component::<Mesh3D>(entity).copied(),
            point_light: world.get_component::<PointLight>(entity).copied(),
            spot_light: world.get_component::<SpotLight>(entity).copied(),
            body: world.get_component::<Body>(entity).copied(),
            collider2d: world.get_component::<Collider2D>(entity).cloned(),
            collider3d: world.get_component::<Collider3D>(entity).cloned(),
            character_body: world.get_component::<CharacterBody>(entity).copied(),
            scripts: world
                .get_component::<ScriptComponents>(entity)
                .map(|s| s.0.clone())
                .unwrap_or_default(),
            children: Vec::new(),
        }
    }

    /// Puts the components of this node, but not its children, on `entity`.
    pub(crate) fn insert_components(&self, world: &mut World, entity: Entity) {
        if let Some(name) = &self.name {
            world.insert_component(entity, Name(name.clone()));
        }
        if let Some(tag) = &self.tag {
            world.insert_component(entity, Tag(tag.clone()));
        }
        if let Some(transform) = self.transform2d {
            world.insert_component(entity, transform);
        }
        if let Some(sprite) = self.sprite2d {
            world.insert_component(entity, sprite);
        }
        if let Some(transform) = self.transform3d {
            world.insert_component(entity, transform);
        }
        if let Some(mesh) = self.mesh3d {
            world.insert_component(entity, mesh);
        }
        if let Some(light) = self.point_light {
            world.insert_component(entity, light);
        }
        if let Some(light) = self.spot_light {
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
        if !self.scripts.is_empty() {
            world.insert_component(entity, ScriptComponents(self.scripts.clone()));
        }
    }
}
