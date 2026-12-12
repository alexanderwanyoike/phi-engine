use phi_core::{Color, Entity, Transform2D, Vec2, World};
use phi_scene::{
    EntityNode, Mesh3D, PointLight, SceneError, SpotLight, Sprite2D, SpriteAssetError,
};
use serde::{Deserialize, Serialize};

use crate::command_error::CommandError;
use crate::mesh_wire::WireMesh3D;
use crate::wire_sprite2d::WireSprite2D;
use crate::wire_transforms::WireTransform2D;
use crate::wire_view_data::WireViewData;

#[derive(Debug, Serialize, Deserialize)]
pub struct WirePointLight {
    pub color: [f32; 4],
    pub intensity: f32,
    pub radius: f32,
    pub shadows: bool,
    pub shadow_depth_bias: f32,
    pub shadow_normal_bias: f32,
}

pub type WireSpotLight = SpotLight<[f32; 4]>;

impl From<&PointLight> for WirePointLight {
    fn from(light: &PointLight) -> Self {
        Self {
            color: light.color.to_array(),
            intensity: light.intensity,
            radius: light.radius,
            shadows: light.shadows,
            shadow_depth_bias: light.shadow_depth_bias,
            shadow_normal_bias: light.shadow_normal_bias,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct WireRenderData {
    #[serde(flatten)]
    pub(crate) views: WireViewData,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite2d: Option<WireSprite2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mesh3d: Option<WireMesh3D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point_light: Option<WirePointLight>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spot_light: Option<WireSpotLight>,
}

impl WireRenderData {
    pub(crate) fn from_world(world: &World, entity: Entity) -> Result<Self, SceneError> {
        Ok(Self {
            views: WireViewData::from_world(world, entity)?,
            sprite2d: world
                .get_component::<Sprite2D>(entity)
                .map(|sprite| WireSprite2D::from_world(*sprite, world))
                .transpose()?,
            mesh3d: world
                .get_component::<Mesh3D>(entity)
                .map(|mesh| WireMesh3D::from_component(mesh, world))
                .transpose()?,
            point_light: world
                .get_component::<PointLight>(entity)
                .map(WirePointLight::from),
            spot_light: world
                .get_component::<SpotLight>(entity)
                .map(|light| light.normalized().map_color(|color| color.to_array())),
        })
    }

    pub(crate) fn from_file(entity: &EntityNode) -> Self {
        Self {
            views: WireViewData::from_file(entity),
            sprite2d: entity.sprite2d.clone().map(WireSprite2D::from_file),
            mesh3d: entity.mesh3d.as_ref().map(WireMesh3D::from_file),
            point_light: entity.point_light.as_ref().map(Into::into),
            spot_light: entity
                .spot_light
                .as_ref()
                .map(|light| light.normalized().map_color(|color| color.to_array())),
        }
    }

    pub(crate) fn resolve_mesh(&mut self, world: &mut World) -> Result<Option<Mesh3D>, SceneError> {
        self.mesh3d
            .take()
            .map(|mesh| mesh.resolve(world))
            .transpose()
    }

    pub(crate) fn apply(
        self,
        world: &mut World,
        entity: Entity,
        transform2d: Option<WireTransform2D>,
        mesh3d: Option<Mesh3D>,
    ) -> Result<(), CommandError> {
        let views = self.views.resolve(world)?;
        let sprite = self
            .sprite2d
            .map(|sprite| sprite.load(world, entity))
            .transpose()
            .map_err(|source| SpriteAssetError::Entity {
                entity: entity.to_u64(),
                source: Box::new(source),
            })?;
        if let Some(t) = transform2d {
            world.insert_component(
                entity,
                Transform2D {
                    position: Vec2::new(t.x, t.y),
                    rotation: t.rotation,
                    scale: Vec2::new(t.scale_x, t.scale_y),
                    z: t.z,
                },
            );
        }
        if let Some(sprite) = sprite {
            world.insert_component(entity, sprite);
        }
        if let Some(mut mesh) = mesh3d {
            // Scene data owns the game material in this protocol.
            mesh.material.file = world
                .get_component::<Mesh3D>(entity)
                .and_then(|previous| previous.material.file);
            world.insert_component(entity, mesh);
        }
        if let Some(p) = self.point_light {
            world.insert_component(
                entity,
                PointLight {
                    color: Color::rgba(p.color[0], p.color[1], p.color[2], p.color[3]),
                    intensity: p.intensity,
                    radius: p.radius,
                    shadows: p.shadows,
                    shadow_depth_bias: p.shadow_depth_bias,
                    shadow_normal_bias: p.shadow_normal_bias,
                },
            );
        }
        views.apply(world, entity);
        Ok(())
    }
}

pub(crate) fn apply_spot_light(world: &mut World, entity: Entity, light: Option<WireSpotLight>) {
    if let Some(light) = light {
        world.insert_component(
            entity,
            light
                .map_color(|[r, g, b, a]| Color::rgba(r, g, b, a))
                .normalized(),
        );
    }
}
