use phi_core::{Color, Entity, Transform2D, Vec2, World};
use phi_scene::{
    view_layer_names, ComponentFile, EntityNode, Mesh3D, PointLight, PointLightFile, SceneError,
    SpotLight, Sprite2D, SpriteAssetError, ViewLayerSelection,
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
    #[serde(default, skip_serializing_if = "is_all")]
    pub shadow_caster_layers: ViewLayerSelection,
}

pub type WireSpotLight = SpotLight<[f32; 4], ViewLayerSelection>;

fn is_all(layers: &ViewLayerSelection) -> bool {
    *layers == ViewLayerSelection::All
}

impl From<&PointLightFile> for WirePointLight {
    fn from(light: &PointLightFile) -> Self {
        Self {
            color: light.color.to_array(),
            intensity: light.intensity,
            radius: light.radius,
            shadows: light.shadows,
            shadow_depth_bias: light.shadow_depth_bias,
            shadow_normal_bias: light.shadow_normal_bias,
            shadow_caster_layers: light.shadow_caster_layers.clone(),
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
                .map(|light| light.to_file(view_layer_names(world)))
                .transpose()?
                .as_ref()
                .map(WirePointLight::from),
            spot_light: world
                .get_component::<SpotLight>(entity)
                .map(|light| light.normalized().to_file(view_layer_names(world)))
                .transpose()?
                .map(|light| light.map_color(|color| color.to_array())),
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
                .clone()
                .map(|light| light.normalized().map_color(|color| color.to_array())),
        }
    }

    pub(crate) fn into_components(
        self,
        entity: Entity,
        transform2d: Option<WireTransform2D>,
    ) -> Result<Vec<ComponentFile>, CommandError> {
        let mut components: Vec<_> = self.views.into_components().collect();
        if let Some(t) = transform2d {
            components.push(ComponentFile::Transform2D(Transform2D {
                position: Vec2::new(t.x, t.y),
                rotation: t.rotation,
                scale: Vec2::new(t.scale_x, t.scale_y),
                z: t.z,
            }));
        }
        if let Some(sprite) = self.sprite2d {
            let file = sprite
                .into_file()
                .map_err(|source| SpriteAssetError::Entity {
                    entity: entity.to_u64(),
                    source: Box::new(source),
                })?;
            components.push(ComponentFile::Sprite2D(file));
        }
        if let Some(mesh) = self.mesh3d {
            components.push(ComponentFile::Mesh3D(Box::new(mesh.into_links()?)));
        }
        if let Some(p) = self.point_light {
            components.push(ComponentFile::PointLight(PointLightFile {
                color: Color::rgba(p.color[0], p.color[1], p.color[2], p.color[3]),
                intensity: p.intensity,
                radius: p.radius,
                shadows: p.shadows,
                shadow_depth_bias: p.shadow_depth_bias,
                shadow_normal_bias: p.shadow_normal_bias,
                shadow_caster_layers: p.shadow_caster_layers,
            }));
        }
        if let Some(light) = self.spot_light {
            components.push(ComponentFile::SpotLight(
                light.map_color(|[r, g, b, a]| Color::rgba(r, g, b, a)),
            ));
        }
        Ok(components)
    }
}
