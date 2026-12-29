use std::{collections::HashMap, sync::Arc};

use phi_core::{Entity, Mat4, Name, Time, Transform2D, Vec2, Vec3, World};
use phi_scene::{
    ancestors, has_zero_scale_in_2d_chain, render_local_transform_3d, render_world_transform_2d,
    render_world_transform_3d, visible_in_tree, visible_in_tree_now, Camera2D, Camera3D,
    DebugLines, DirectionalLight, Environment, GlobalTransform2D, GlobalTransform3D, Mesh3D,
    MeshSource3D, NotShadowCaster, NotShadowReceiver, ParticleDraws, PointLight,
    PostProcessSettings, SkinnedMesh3D, SpotLight, Sprite2D, ViewLayer,
};
use phi_ui::{UiDrawList, UiFonts, UiLayout, UiViewport};

use crate::{
    draw_order_2d, normal_map_warnings::warn_normal_maps_without_uv0, skin_extract::append_skin,
    Camera2DDesc, Camera3DDesc, FrameDesc, FrameStats, FrameStatsOverlay, GraphicsSettings,
    MeshInstanceDesc, ParticleFrame, PointLightDesc, RenderAssets, SpotCone, SpotLightDesc,
    SpriteDesc, SunDesc, UiFrameDesc,
};

type TransformLookup<T> = fn(&World, Entity) -> Option<T>;
type VisibleLookup = fn(&World, Entity) -> bool;

/// The extract of a frame, and the rule for `Hidden` that its particle draws use.
#[derive(Clone, Copy)]
pub(crate) struct Extract {
    pub(crate) frame: fn(&World) -> FrameDesc,
    pub(crate) visible: VisibleLookup,
}

impl Extract {
    /// For a world with no transform walk.
    pub(crate) const NOW: Self = Self {
        frame: FrameDesc::extract,
        visible: visible_in_tree_now,
    };
    /// After `propagate_transforms`.
    pub(crate) const PROPAGATED: Self = Self {
        frame: FrameDesc::extract_propagated,
        visible: visible_in_tree,
    };
}

impl FrameDesc {
    /// Reads a fresh frame from the world without changing the cached transforms. It copies the
    /// `ParticleDraws` resource. Only the extract step of `RenderPlugin` takes them with no copy.
    pub fn extract(world: &World) -> Self {
        Self::read(
            world,
            render_world_transform_2d,
            render_world_transform_3d,
            visible_in_tree_now,
        )
    }

    pub(crate) fn extract_propagated(world: &World) -> Self {
        Self::read(
            world,
            |world, entity| world.get_component::<GlobalTransform2D>(entity).copied(),
            |world, entity| world.get_component::<GlobalTransform3D>(entity).copied(),
            visible_in_tree,
        )
    }

    fn read(
        world: &World,
        transform_2d: TransformLookup<GlobalTransform2D>,
        transform_3d: TransformLookup<GlobalTransform3D>,
        visible: VisibleLookup,
    ) -> Self {
        let camera_2d = resource_or_default::<Camera2D>(world);
        let camera = resource_or_default::<Camera3D>(world);
        let camera_3d = Camera3DDesc {
            position: camera.position,
            target: camera.target,
            up: camera.up,
            fov_y_degrees: camera.fov_y_degrees,
            near: camera.near,
            far: camera.far,
            layer_mask: camera.layers,
        };
        let sun = resource_or_default::<DirectionalLight>(world);
        let assets = RenderAssets::extract(world);
        let (mut meshes, joint_matrices) = meshes(world, transform_3d, visible, &assets);
        let material_params = resolve_materials(world, &mut meshes);
        let (views, skipped_views) =
            crate::texture_view_extract::texture_views(world, transform_2d, transform_3d);
        let sprites = sprites(world, transform_2d, visible);
        let texture_entity_names =
            texture_entity_names(world, &views, &skipped_views, &meshes, &sprites);
        Self {
            assets,
            screen_effects: world
                .get_resource::<phi_scene::ScreenEffects>()
                .map(|effects| effects.files.clone())
                .unwrap_or_default(),
            sky: world
                .get_resource::<phi_scene::Sky>()
                .cloned()
                .unwrap_or_default(),
            camera_2d: Camera2DDesc {
                position: camera_2d.position,
                half_height: camera_2d.half_height,
                clear: camera_2d.clear,
                layer_mask: camera_2d.layers,
            },
            camera_3d,
            views,
            skipped_views,
            texture_entity_names,
            render_textures: crate::texture_view_extract::render_textures(world),
            environment: resource_or_default::<Environment>(world),
            sun: SunDesc {
                direction: sun.direction,
                color: sun.color,
                intensity: sun.intensity,
                shadows: sun.shadows,
                shadow_depth_bias: sun.shadow_depth_bias,
                shadow_normal_bias: sun.shadow_normal_bias,
                shadow_caster_mask: sun.shadow_caster_layers,
            },
            point_lights: point_lights(world, transform_3d, visible),
            spot_lights: spot_lights(world, transform_3d, visible),
            meshes,
            material_params,
            joint_matrices,
            sprites,
            particles: ParticleFrame::new(
                world,
                world
                    .get_resource::<ParticleDraws>()
                    .cloned()
                    .unwrap_or_default(),
                &camera_3d,
                resource_or_default::<GraphicsSettings>(world).msaa,
                visible,
            ),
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

fn point_lights(
    world: &World,
    transform: TransformLookup<GlobalTransform3D>,
    visible: VisibleLookup,
) -> Vec<PointLightDesc> {
    world
        .query::<PointLight>()
        .into_iter()
        .filter(|&(entity, _)| visible(world, entity))
        .filter_map(|(entity, light)| {
            let GlobalTransform3D(affine) = transform(world, entity)?;
            Some(PointLightDesc {
                position: affine.translation.into(),
                color: light.color,
                intensity: light.intensity,
                radius: light.radius,
                shadows: light.shadows,
                shadow_depth_bias: light.shadow_depth_bias,
                shadow_normal_bias: light.shadow_normal_bias,
                shadow_caster_mask: light.shadow_caster_layers,
            })
        })
        .collect()
}

fn spot_lights(
    world: &World,
    transform: TransformLookup<GlobalTransform3D>,
    visible: VisibleLookup,
) -> Vec<SpotLightDesc> {
    world
        .query::<SpotLight>()
        .into_iter()
        .filter(|&(entity, _)| visible(world, entity))
        .filter_map(|(entity, light)| {
            let GlobalTransform3D(affine) = transform(world, entity)?;
            // The cone and its range are properties of the light, independent of its own scale.
            let forward = render_local_transform_3d(world, entity)?.rotation * Vec3::NEG_Z;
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
                shadow_caster_mask: light.shadow_caster_layers,
            })
        })
        .collect()
}

fn resolve_materials(
    world: &World,
    meshes: &mut [MeshInstanceDesc],
) -> HashMap<Entity, Arc<phi_scene::MaterialParams<phi_scene::TextureLink>>> {
    let default = world.get_resource::<phi_scene::DefaultMaterial>();
    let mut overrides = HashMap::new();
    for mesh in meshes {
        let Some(entity) = mesh.entity else { continue };
        // Overrides belong to the scene choice. Export must still distinguish inheritance.
        let selected = mesh.material.file;
        if selected.is_none() {
            let Some(default) = default else { continue };
            if world
                .get_component::<phi_scene::StandardMaterial>(entity)
                .is_some()
            {
                continue;
            }
            mesh.material.file = Some(default.0);
        }
        if let Some(params) = world
            .get_component::<phi_scene::MeshMaterialParams>(entity)
            .and_then(|params| params.for_file(selected))
            .filter(|params| !params.is_empty())
        {
            overrides.insert(entity, params.clone());
        }
    }
    overrides
}

fn meshes(
    world: &World,
    transform: TransformLookup<GlobalTransform3D>,
    visible: VisibleLookup,
    assets: &RenderAssets,
) -> (Vec<MeshInstanceDesc>, Vec<Mat4>) {
    let mut joint_matrices = Vec::new();
    let meshes = world
        .query::<Mesh3D>()
        .into_iter()
        .filter(|&(entity, mesh)| mesh.visible && visible(world, entity))
        .filter_map(|(entity, mesh)| {
            let GlobalTransform3D(affine) = transform(world, entity)?;
            let skin = if let Some(component) = world.get_component::<SkinnedMesh3D>(entity) {
                let MeshSource3D::Asset(handle) = mesh.source else {
                    return None;
                };
                Some(append_skin(
                    world,
                    component,
                    assets.meshes.get(handle)?,
                    &assets.skins,
                    transform,
                    &mut joint_matrices,
                )?)
            } else {
                None
            };
            Some(MeshInstanceDesc {
                entity: Some(entity),
                mesh: mesh.source,
                transform: if skin.is_some() {
                    Mat4::IDENTITY
                } else {
                    Mat4::from(affine)
                },
                material: mesh.material,
                not_shadow_caster: world.get_component::<NotShadowCaster>(entity).is_some(),
                not_shadow_receiver: world.get_component::<NotShadowReceiver>(entity).is_some(),
                skin,
                layer_bit: layer_bit(world, entity),
            })
        })
        .collect();
    (meshes, joint_matrices)
}

fn texture_entity_names(
    world: &World,
    views: &[crate::ViewDesc],
    skipped: &[crate::SkippedView],
    meshes: &[MeshInstanceDesc],
    sprites: &[SpriteDesc],
) -> HashMap<Entity, String> {
    if views.is_empty() && skipped.is_empty() {
        return HashMap::new();
    }
    views
        .iter()
        .map(|view| view.entity)
        .chain(skipped.iter().map(|view| view.entity))
        .chain(meshes.iter().filter_map(|mesh| {
            let has_texture = mesh.material.render_texture_links().next().is_some()
                || mesh.material.file.is_some();
            has_texture.then_some(mesh.entity).flatten()
        }))
        .chain(sprites.iter().filter_map(|sprite| {
            matches!(sprite.image, Some(phi_scene::TextureLink::Render(_)))
                .then_some(sprite.entity)
                .flatten()
        }))
        .map(|entity| {
            let mut path: Vec<_> = std::iter::once(entity)
                .chain(ancestors(world, entity))
                .map(|part| {
                    world
                        .get_component::<Name>(part)
                        .map_or_else(|| part.to_u64().to_string(), |name| name.0.clone())
                })
                .collect();
            path.reverse();
            (entity, path.join("/"))
        })
        .collect()
}

pub(crate) fn layer_bit(world: &World, entity: Entity) -> u32 {
    world
        .get_component::<ViewLayer>(entity)
        .copied()
        .unwrap_or_default()
        .bit()
}

fn sprites(
    world: &World,
    transform: TransformLookup<GlobalTransform2D>,
    visible: VisibleLookup,
) -> Vec<SpriteDesc> {
    let mut sprites: Vec<_> = world
        .query::<Sprite2D>()
        .into_iter()
        .filter(|&(entity, sprite)| sprite.visible && visible(world, entity))
        .filter_map(|(entity, sprite)| {
            let global = transform(world, entity)?;
            Some((
                entity,
                SpriteDesc {
                    entity: Some(entity),
                    transform: sprite_transform(world, entity, global),
                    shape: sprite.shape,
                    color: sprite.color,
                    emissive: sprite.emissive,
                    image: sprite.image,
                    region: sprite.region,
                    filter: sprite.filter,
                    shape_half_size: sprite.shape_half_size,
                    layer_bit: layer_bit(world, entity),
                },
            ))
        })
        .collect();
    sprites.sort_unstable_by(|(a_id, a), (b_id, b)| {
        draw_order_2d((a.transform.z, *a_id), (b.transform.z, *b_id))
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

pub(crate) fn extract_frame(world: &mut World, extract: Extract) {
    refresh_overlay(world);
    // The frame takes the draws, so that the instances are not copied each frame.
    let draws = world.remove_resource::<ParticleDraws>();
    let mut frame = (extract.frame)(world);
    warn_normal_maps_without_uv0(world, &frame);
    if let Some(draws) = draws {
        frame.particles = std::mem::take(&mut frame.particles).with_draws(
            world,
            draws,
            &frame.camera_3d,
            extract.visible,
        );
    }
    world.insert_resource(frame);
}
