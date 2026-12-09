use std::sync::Arc;

use phi_core::{Entity, Mat4, Time, Transform2D, Transform3D, Vec2, Vec3, World};
use phi_scene::{
    ancestors, has_interpolated_body_3d, has_zero_scale_in_2d_chain, world_transform_2d,
    world_transform_3d, Camera2D, Camera3D, DebugLines, DirectionalLight, Environment,
    GlobalTransform2D, GlobalTransform3D, InterpolatedPose3D, Mesh3D, NotShadowCaster,
    NotShadowReceiver, PhysicsInterpolationEnabled, PointLight, PostProcessSettings, SpotLight,
    Sprite2D,
};
use phi_ui::{UiDrawList, UiFonts, UiLayout, UiViewport};

use crate::{
    Camera2DDesc, Camera3DDesc, FrameDesc, FrameStats, FrameStatsOverlay, GraphicsSettings,
    MeshInstanceDesc, PointLightDesc, SpotCone, SpotLightDesc, SpriteDesc, SunDesc, UiFrameDesc,
};

type TransformLookup<T> = fn(&World, Entity) -> Option<T>;

impl FrameDesc {
    /// Reads a fresh frame from the world without changing the cached transforms.
    pub fn extract(world: &World) -> Self {
        Self::read(world, world_transform_2d, world_transform_3d)
    }

    pub(crate) fn extract_propagated(world: &World) -> Self {
        Self::read(
            world,
            |world, entity| world.get_component::<GlobalTransform2D>(entity).copied(),
            |world, entity| world.get_component::<GlobalTransform3D>(entity).copied(),
        )
    }

    fn read(
        world: &World,
        transform_2d: TransformLookup<GlobalTransform2D>,
        transform_3d: TransformLookup<GlobalTransform3D>,
    ) -> Self {
        let camera_2d = resource_or_default::<Camera2D>(world);
        let camera_3d = resource_or_default::<Camera3D>(world);
        let sun = resource_or_default::<DirectionalLight>(world);
        Self {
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
            point_lights: point_lights(world, transform_3d),
            spot_lights: spot_lights(world, transform_3d),
            meshes: meshes(world, transform_3d),
            sprites: sprites(world, transform_2d),
            ui: ui(world),
            debug_lines: world
                .get_resource::<DebugLines>()
                .cloned()
                .unwrap_or_default(),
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

fn render_transform(world: &World, entity: Entity) -> Option<Transform3D> {
    let transform = *world.get_component::<Transform3D>(entity)?;
    if !resource_or_default::<PhysicsInterpolationEnabled>(world).0 {
        return Some(transform);
    }
    let Some(pose) = world.get_component::<InterpolatedPose3D>(entity) else {
        return Some(transform);
    };
    if !has_interpolated_body_3d(world, entity) {
        return Some(transform);
    }
    let fraction = world
        .get_resource::<Time>()
        .map_or(0.0, Time::fixed_fraction);
    Some(pose.transform(fraction, transform.scale))
}

fn point_lights(
    world: &World,
    transform: TransformLookup<GlobalTransform3D>,
) -> Vec<PointLightDesc> {
    world
        .query::<PointLight>()
        .into_iter()
        .filter_map(|(entity, light)| {
            let global = transform(world, entity)?;
            let GlobalTransform3D(affine) = if has_interpolated_body_3d(world, entity) {
                render_transform(world, entity).map_or(global, GlobalTransform3D::from)
            } else {
                global
            };
            Some(PointLightDesc {
                position: affine.translation.into(),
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

fn spot_lights(world: &World, transform: TransformLookup<GlobalTransform3D>) -> Vec<SpotLightDesc> {
    world
        .query::<SpotLight>()
        .into_iter()
        .filter_map(|(entity, light)| {
            let global = transform(world, entity)?;
            let GlobalTransform3D(affine) = if has_interpolated_body_3d(world, entity) {
                render_transform(world, entity).map_or(global, GlobalTransform3D::from)
            } else {
                global
            };
            // The cone and its range are properties of the light, independent of its own scale.
            let forward = world.get_component::<Transform3D>(entity)?.rotation * Vec3::NEG_Z;
            let direction = ancestors(world, entity)
                .next()
                .and_then(|parent| transform(world, parent))
                .map_or(forward, |GlobalTransform3D(parent)| {
                    parent.transform_vector3(forward)
                });
            Some(SpotLightDesc {
                position: affine.translation.into(),
                direction: direction.normalize_or_zero(),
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

fn meshes(world: &World, transform: TransformLookup<GlobalTransform3D>) -> Vec<MeshInstanceDesc> {
    world
        .query::<Mesh3D>()
        .into_iter()
        .filter(|(_, mesh)| mesh.visible)
        .filter_map(|(entity, mesh)| {
            let global = transform(world, entity)?;
            let GlobalTransform3D(affine) = if has_interpolated_body_3d(world, entity) {
                render_transform(world, entity).map_or(global, GlobalTransform3D::from)
            } else {
                global
            };
            Some(MeshInstanceDesc {
                shape: mesh.shape,
                transform: Mat4::from(affine),
                material: mesh.material,
                not_shadow_caster: world.get_component::<NotShadowCaster>(entity).is_some(),
                not_shadow_receiver: world.get_component::<NotShadowReceiver>(entity).is_some(),
            })
        })
        .collect()
}

fn sprites(world: &World, transform: TransformLookup<GlobalTransform2D>) -> Vec<SpriteDesc> {
    let mut sprites: Vec<_> = world
        .query::<Sprite2D>()
        .into_iter()
        .filter(|(_, sprite)| sprite.visible)
        .filter_map(|(entity, sprite)| {
            let global = transform(world, entity)?;
            Some((
                entity.to_u64(),
                SpriteDesc {
                    transform: sprite_transform(world, entity, global),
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

fn sprite_transform(world: &World, entity: Entity, global: GlobalTransform2D) -> Transform2D {
    let GlobalTransform2D { affine, z } = global;
    let (x, y) = (affine.matrix2.x_axis, affine.matrix2.y_axis);
    // A finite f32 axis can overflow or underflow when squared at the same precision.
    let (wide_x, wide_y) = (x.as_dvec2(), y.as_dvec2());
    let determinant = wide_x.perp_dot(wide_y);
    // Matrix products can leave a nonzero determinant after a local scale collapses the area.
    let collapsed = determinant == 0.0 || has_zero_scale_in_2d_chain(world, entity);
    let (scale, rotation) = if y == Vec2::ZERO {
        (Vec2::new(wide_x.length() as f32, 0.0), x.to_angle())
    } else {
        let scale_x = if collapsed {
            0.0
        } else {
            (wide_x.length() * determinant.signum()) as f32
        };
        (
            Vec2::new(scale_x, wide_y.length() as f32),
            Vec2::new(y.y, -y.x).to_angle(),
        )
    };
    Transform2D {
        position: affine.translation,
        rotation,
        scale,
        z,
    }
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

pub(crate) fn extract_frame(world: &mut World, extract: fn(&World) -> FrameDesc) {
    refresh_overlay(world);
    let frame = extract(world);
    world.insert_resource(frame);
}
