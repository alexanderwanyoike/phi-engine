use std::sync::Arc;

use phi_core::{Time, Transform2D, Transform3D, Vec3, World};
use phi_scene::{
    Camera2D, Camera3D, DirectionalLight, Environment, Mesh3D, NotShadowCaster, NotShadowReceiver,
    PointLight, PostProcessSettings, SpotLight, Sprite2D,
};
use phi_ui::{UiDrawList, UiFonts, UiLayout, UiViewport};

use crate::{
    Camera2DDesc, Camera3DDesc, FrameDesc, FrameStats, FrameStatsOverlay, GraphicsSettings,
    MeshInstanceDesc, PointLightDesc, RenderAssets, SpotCone, SpotLightDesc, SpriteDesc, SunDesc,
    UiFrameDesc,
};

impl FrameDesc {
    /// Reads what the frame shows from the world. A world with no camera, no sun, no
    /// environment or no post-process settings gets the default of the scene for each.
    pub fn extract(world: &World) -> Self {
        let camera_2d = resource_or_default::<Camera2D>(world);
        let camera_3d = resource_or_default::<Camera3D>(world);
        let sun = resource_or_default::<DirectionalLight>(world);
        Self {
            assets: RenderAssets::extract(world),
            camera_2d: Camera2DDesc {
                position: camera_2d.position,
                half_height: camera_2d.half_height,
                clear_color: camera_2d.clear_color,
            },
            camera_3d: Camera3DDesc {
                position: camera_3d.position,
                target: camera_3d.target,
                up: camera_3d.up,
                fov_y_degrees: camera_3d.fov_y_degrees,
                near: camera_3d.near,
                far: camera_3d.far,
            },
            environment: resource_or_default::<Environment>(world),
            sun: SunDesc {
                direction: sun.direction,
                color: sun.color,
                intensity: sun.intensity,
                shadows: sun.shadows,
                shadow_depth_bias: sun.shadow_depth_bias,
                shadow_normal_bias: sun.shadow_normal_bias,
            },
            point_lights: point_lights(world),
            spot_lights: spot_lights(world),
            meshes: meshes(world),
            sprites: sprites(world),
            ui: ui(world),
            post: resource_or_default::<PostProcessSettings>(world),
            graphics: resource_or_default::<GraphicsSettings>(world),
            time: world
                .get_resource::<Time>()
                .map_or(0.0, |time| time.elapsed as f32),
        }
    }
}

fn resource_or_default<R: Copy + Default + 'static>(world: &World) -> R {
    world.get_resource::<R>().copied().unwrap_or_default()
}

fn point_lights(world: &World) -> Vec<PointLightDesc> {
    world
        .query::<PointLight>()
        .into_iter()
        .filter_map(|(entity, light)| {
            let transform = world.get_component::<Transform3D>(entity)?;
            Some(PointLightDesc {
                position: transform.position,
                color: light.color,
                intensity: light.intensity,
                radius: light.radius,
                shadows: light.shadows,
                shadow_depth_bias: light.shadow_depth_bias,
                shadow_normal_bias: light.shadow_normal_bias,
            })
        })
        .collect()
}

fn spot_lights(world: &World) -> Vec<SpotLightDesc> {
    world
        .query::<SpotLight>()
        .into_iter()
        .filter_map(|(entity, light)| {
            let transform = world.get_component::<Transform3D>(entity)?;
            Some(SpotLightDesc {
                position: transform.position,
                direction: (transform.rotation * Vec3::NEG_Z).normalize_or_zero(),
                color: light.color,
                intensity: light.intensity,
                range: light.range.max(0.0),
                cone: SpotCone::new(light.inner_angle, light.outer_angle),
                shadows: light.shadows,
                shadow_depth_bias: light.shadow_depth_bias,
                shadow_normal_bias: light.shadow_normal_bias,
            })
        })
        .collect()
}

fn meshes(world: &World) -> Vec<MeshInstanceDesc> {
    world
        .query::<Mesh3D>()
        .into_iter()
        .filter(|(_, mesh)| mesh.visible)
        .filter_map(|(entity, mesh)| {
            let transform = world.get_component::<Transform3D>(entity)?;
            Some(MeshInstanceDesc {
                mesh: mesh.source,
                transform: transform.matrix(),
                material: mesh.material,
                not_shadow_caster: world.get_component::<NotShadowCaster>(entity).is_some(),
                not_shadow_receiver: world.get_component::<NotShadowReceiver>(entity).is_some(),
            })
        })
        .collect()
}

fn sprites(world: &World) -> Vec<SpriteDesc> {
    let mut sprites: Vec<_> = world
        .query::<Sprite2D>()
        .into_iter()
        .filter(|(_, sprite)| sprite.visible)
        .filter_map(|(entity, sprite)| {
            let transform = world.get_component::<Transform2D>(entity)?;
            Some((
                entity.to_u64(),
                SpriteDesc {
                    transform: *transform,
                    shape: sprite.shape,
                    color: sprite.color,
                    emissive: sprite.emissive,
                },
            ))
        })
        .collect();
    sprites.sort_unstable_by(|(a_id, a), (b_id, b)| {
        let a_z = a.transform.z;
        let b_z = b.transform.z;
        a_z.partial_cmp(&b_z)
            .unwrap_or_else(|| a_z.total_cmp(&b_z))
            .then_with(|| a_id.cmp(b_id))
    });
    sprites.into_iter().map(|(_, sprite)| sprite).collect()
}

fn ui(world: &World) -> UiFrameDesc {
    let draw_list = world
        .get_resource::<UiDrawList>()
        .cloned()
        .unwrap_or_default();
    let texts = match world.get_resource::<UiLayout>() {
        Some(layout) => draw_list
            .layers
            .iter()
            .flat_map(|layer| &layer.texts)
            .filter_map(|area| Some((area.element, Arc::clone(layout.text(area.element)?))))
            .collect(),
        None => Default::default(),
    };
    let overlay = world
        .get_resource::<FrameStatsOverlay>()
        .and_then(FrameStatsOverlay::frame)
        .cloned();
    UiFrameDesc {
        draw_list,
        texts,
        overlay,
    }
}

fn refresh_overlay(world: &mut World) {
    let Some(mut overlay) = world.remove_resource::<FrameStatsOverlay>() else {
        return;
    };
    if overlay.visible() {
        let stats = world.get_resource::<FrameStats>().cloned();
        let viewport = world
            .get_resource::<UiViewport>()
            .copied()
            .unwrap_or_default();
        if let (Some(stats), Some(fonts)) = (stats, world.get_resource_mut::<UiFonts>()) {
            if let Err(error) = overlay.refresh(&stats, &viewport, fonts) {
                tracing::warn!(%error, "Could not lay out the stats overlay");
            }
        }
    }
    world.insert_resource(overlay);
}

pub(crate) fn extract_frame(world: &mut World) {
    refresh_overlay(world);
    let frame = FrameDesc::extract(world);
    world.insert_resource(frame);
}
