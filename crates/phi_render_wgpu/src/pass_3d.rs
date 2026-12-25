use crate::mesh_store::MeshStore;
use bytemuck::{Pod, Zeroable};
use phi_render::{
    Camera2DDesc, FrameDesc, LightList, RenderLevel, SkinningWarnings, ViewCamera, ViewDesc,
    MAX_FRAME_LIGHTS,
};

use crate::ambient_occlusion::AoPass;
use crate::frame_textures::FrameTextures;
use crate::lighting_bindings::LightingBindings;
use crate::material_bindings::{MaterialBindings, MAP_COUNT};
use crate::shadow_pass::ShadowPass;
use crate::sky_light::{FileSkyLight, SkyLight};
use crate::sky_pass::{SkyDepth, SkyPass, SkyViewTarget};
use crate::{ImageColorSpace, RenderError};
use phi_core::Entity;
use phi_render::Msaa;
use phi_scene::{CameraClear, TextureLink};
use std::collections::HashMap;
use view_resources::ViewResources;

use crate::local_light_gpu::LocalLightGpu;

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub(crate) const MESH_FORWARD_VERTEX: &str = "vs_main";
pub(crate) const MESH_FORWARD_FRAGMENT: &str = "fs_main";

/// The view and outputs of a mesh depth shader.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DepthPass {
    Shadow,
    AmbientOcclusion,
}

pub(crate) use crate::mesh_draw::MeshDrawRange;
use crate::mesh_draw::{MeshBatches, MeshViewFilter};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene3DUniform {
    view_proj: [[f32; 4]; 4],
    camera_pos: [f32; 4],
    sun_dir_intensity: [f32; 4],
    sun_color: [f32; 4],
    sky_ambient: [f32; 4],
    ground_ambient: [f32; 4],
    fog_color: [f32; 4],
    /// x is the fog density. y, z and w are not used.
    fog_params: [f32; 4],
    sky_light: [f32; 4],
    view_size_time: [f32; 4],
    /// x and y are the sine and the cosine of the turn of the sky. z and w are not used.
    sky_turn: [f32; 4],
}

/// Forward PBR pass for both GPU levels.
pub struct Pass3D {
    sky: SkyPass,
    pipelines: ForwardPipelines,
    texture_pipelines: Option<ForwardPipelines>,
    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    game_materials: game_material_pipelines::GameMaterialPipelines,
    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    game_groups: game_material_groups::GameMaterialGroups,
    sky_light: SkyLight,

    main: ViewResources,
    views: HashMap<Entity, ViewResources>,
    lights_buf: wgpu::Buffer,
    shadows: ShadowPass,
    lighting: LightingBindings,
    materials: MaterialBindings,
    pub(crate) ao: Option<AoPass>,
    level: RenderLevel,

    meshes: MeshStore,
    skin_warnings: SkinningWarnings,
}

mod constructor;
mod depth_draw;
mod forward_mesh;
mod game_material_draw;
#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
mod game_material_groups;
#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
mod game_material_pipelines;
#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
pub(crate) mod game_material_values;
#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
mod game_vertex_pipelines;
#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
mod vertex_texture_copies;
mod view_resources;

struct ForwardPipelines {
    pbr: forward_mesh::MeshForwardPipelines,
}

pub(crate) struct PreparedViews {
    pub(crate) main: Vec<MeshDrawRange>,
    pub(crate) textures: HashMap<Entity, PreparedTextureView>,
}

pub(crate) struct PreparedTextureView {
    pub(crate) entity: Entity,
    pub(crate) clear: CameraClear,
    ranges: Vec<MeshDrawRange>,
}

struct ViewDraw<'a> {
    buffers: &'a ViewResources,
    pipelines: &'a ForwardPipelines,
    lighting: &'a wgpu::BindGroup,
    forward: Option<&'a wgpu::BindGroup>,
    samples: Msaa,
    sky: Option<SkyViewTarget>,
    texture: bool,
}

impl Pass3D {
    #[cfg(test)]
    pub(crate) fn texture_view_count(&self) -> usize {
        self.views.len()
    }

    /// The `Scene3DUniform` buffer of the main view.
    pub(crate) fn scene_buffer(&self) -> &wgpu::Buffer {
        self.main.scene_buffer()
    }

    /// The `Scene3DUniform` buffer of a prepared 3D texture view.
    pub(crate) fn texture_scene_buffer(&self, entity: Entity) -> Option<&wgpu::Buffer> {
        self.views.get(&entity).map(ViewResources::scene_buffer)
    }

    pub(crate) fn retain_texture_views(&mut self, views: &[ViewDesc]) {
        let live = |entity: Entity| {
            views
                .iter()
                .any(|view| view.entity == entity && matches!(view.camera, ViewCamera::ThreeD(_)))
        };
        self.views.retain(|entity, _| live(*entity));
        self.sky.retain_views(|entity| {
            views
                .iter()
                .any(|view| view.entity == entity && view.camera.clear() == CameraClear::Sky)
        });
    }

    /// Writes the sky of the main views and prepares the game sky. Call it before `prepare`
    /// and before a 2D view draws its sky.
    pub(crate) fn prepare_sky(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        size: (u32, u32),
        textures: &mut FrameTextures<'_>,
    ) {
        let aspect = size.0 as f32 / size.1 as f32;
        self.sky.prepare(device, queue, frame, aspect, textures);
    }

    /// Writes the sky of a 2D texture view that clears to the sky.
    pub(crate) fn prepare_sky_2d(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        entity: Entity,
        camera: (&Camera2DDesc, f32),
        frame: &FrameDesc,
    ) {
        self.sky
            .prepare_view_2d(device, queue, entity, camera, frame);
    }

    /// Draws the sky of a 2D view.
    pub(crate) fn draw_sky_2d(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        pass: (Msaa, SkyDepth),
        target: SkyViewTarget,
        forward: Option<&wgpu::BindGroup>,
    ) {
        self.sky.draw(rpass, pass, target, forward);
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        size: (u32, u32),
        textures: &mut FrameTextures<'_>,
    ) -> Result<PreparedViews, RenderError> {
        self.meshes.prepare(device, frame);
        let aspect = size.0 as f32 / size.1 as f32;
        self.shadows
            .prepare(device, queue, frame, self.level, aspect);
        let cam = &frame.camera_3d;
        let sun = &frame.sun;
        let environment = &frame.environment;

        let projection = cam.projection(aspect);
        let view = projection.view;
        let proj = projection.projection;
        let view_proj = projection.view_projection();
        if let Some(ao) = &mut self.ao {
            ao.prepare(device, queue, frame, size, (view, proj));
        }
        self.lighting
            .refresh(device, &self.shadows, self.ao.as_ref());

        let mut lights = [LocalLightGpu::zeroed(); MAX_FRAME_LIGHTS];
        for (slot, light) in lights.iter_mut().zip(frame.local_lights()) {
            *slot = light.into();
        }
        queue.write_buffer(&self.lights_buf, 0, bytemuck::cast_slice(&lights));

        let dir = sun.direction.normalize_or_zero();
        let uniform = Scene3DUniform {
            view_proj: view_proj.to_cols_array_2d(),
            camera_pos: [cam.position.x, cam.position.y, cam.position.z, 1.0],
            sun_dir_intensity: [dir.x, dir.y, dir.z, sun.intensity],
            sun_color: sun.color.to_array(),
            sky_ambient: environment.sky_ambient.to_array(),
            ground_ambient: environment.ground_ambient.to_array(),
            fog_color: environment.fog_color.to_array(),
            fog_params: [environment.fog_density, 0.0, 0.0, 0.0],
            sky_light: self.sky_light.prepare(
                device,
                queue,
                environment,
                sun,
                self.sky.light(),
                frame.sky.light_file.as_ref().map(|file| FileSkyLight {
                    file,
                    cubes: &frame.assets.cube_maps,
                }),
            ),
            view_size_time: [size.0 as f32, size.1 as f32, frame.time, 0.0],
            sky_turn: crate::sky_turn::turn_uniform(environment),
        };
        let bounds = crate::frustum::Bounds::for_frame(frame, |mesh| {
            #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
            {
                crate::material_bindings::GameMaterialKey::for_mesh(frame, mesh)
                    .is_some_and(|key| self.game_materials.has_vertex_hook(key))
            }
            #[cfg(not(any(target_arch = "wasm32", feature = "shader-composer")))]
            {
                let _ = mesh;
                false
            }
        });
        let light_lists = LightList::for_frame(frame);
        let batches = MeshBatches::prepare(
            frame,
            &self.meshes,
            projection,
            &light_lists,
            &mut self.skin_warnings,
            MeshViewFilter {
                bounds: &bounds,
                mask: cam.layer_mask,
                shadow_views: self.shadows.views(),
            },
            |_, _| true,
        );
        if self.main.upload(
            device,
            queue,
            &self.lights_buf,
            &self.sky_light,
            &uniform,
            &batches,
        ) {
            self.shadows.replace_skin_groups(device, &self.main.joints);
        }

        let mut prepared = PreparedViews {
            main: batches.ranges,
            textures: HashMap::with_capacity(frame.views.len()),
        };
        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        let game_materials = &self.game_materials;
        for view in &frame.views {
            let ViewCamera::ThreeD(camera) = view.camera else {
                continue;
            };
            let (width, height) = textures.targets.get(view.target)?.size();
            let aspect = width as f32 / height as f32;
            let projection = match camera.projection(aspect) {
                Ok(projection) => projection,
                Err(error) => {
                    textures.feedback.report_skip(
                        frame,
                        view.entity,
                        phi_render::TextureCameraKind::ThreeD,
                        error.into(),
                    );
                    continue;
                }
            };
            if camera.clear == CameraClear::Sky {
                self.sky
                    .prepare_view(device, queue, view.entity, (&camera.camera, aspect), frame);
            }
            let batches = MeshBatches::prepare(
                frame,
                &self.meshes,
                projection,
                &light_lists,
                &mut self.skin_warnings,
                MeshViewFilter {
                    bounds: &bounds,
                    mask: camera.camera.layer_mask,
                    shadow_views: &[],
                },
                |index, mesh| {
                    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
                    let extra = game_materials.forward_links(
                        crate::material_bindings::GameMaterialKey::for_mesh(frame, mesh),
                    );
                    #[cfg(not(any(target_arch = "wasm32", feature = "shader-composer")))]
                    let extra = [];
                    !textures.feedback.skip_mesh(frame, view, index, mesh, extra)
                },
            );
            let buffers = self.views.entry(view.entity).or_insert_with(|| {
                ViewResources::new(
                    device,
                    &self.lights_buf,
                    &self.sky_light,
                    self.level,
                    self.main.scene_bindings.layouts.clone(),
                )
            });
            let uniform = Scene3DUniform {
                view_proj: projection.view_projection().to_cols_array_2d(),
                camera_pos: camera.camera.position.extend(1.0).to_array(),
                view_size_time: [width as f32, height as f32, frame.time, 0.0],
                ..uniform
            };
            buffers.upload(
                device,
                queue,
                &self.lights_buf,
                &self.sky_light,
                &uniform,
                &batches,
            );
            prepared.textures.insert(
                view.entity,
                PreparedTextureView {
                    entity: view.entity,
                    clear: camera.clear,
                    ranges: batches.ranges,
                },
            );
        }

        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        {
            game_materials.add_passes(&mut prepared.main);
            for view in prepared.textures.values_mut() {
                game_materials.add_passes(&mut view.ranges);
            }
        }
        let ranges = prepared
            .main
            .iter()
            .chain(prepared.textures.values().flat_map(|view| &view.ranges))
            .filter(|draw| draw.pass.visible);
        let forward = ranges.clone().map(|draw| (draw.pass.material, None));
        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        let materials = forward.chain(
            prepared
                .main
                .iter()
                .filter(|draw| draw.pass.material.game.is_some_and(|key| key.is_primary()))
                .flat_map(|draw| {
                    let material = draw.pass.material;
                    [
                        (self.shadows.slot_count() > 0 && !draw.casters.is_empty())
                            .then(|| (material.for_shadow(), Some(DepthPass::Shadow))),
                        (self.ao.as_ref().is_some_and(AoPass::is_active)
                            && draw.pass.visible
                            && !draw.pass.transparent)
                            .then_some((material, Some(DepthPass::AmbientOcclusion))),
                    ]
                    .into_iter()
                    .flatten()
                }),
        );
        #[cfg(not(any(target_arch = "wasm32", feature = "shader-composer")))]
        let materials = forward;
        for (material, pass) in materials.clone() {
            let maps = if pass.is_some() {
                [(None, ImageColorSpace::Srgb); MAP_COUNT]
            } else {
                material.maps.links()
            };
            let game_links = self
                .material_texture_links(material.game, pass)
                .map(|link| (link, ImageColorSpace::Srgb));
            for (link, color) in maps.into_iter().chain(game_links) {
                if let Some(TextureLink::Image(handle)) = link {
                    textures
                        .images
                        .upload(device, queue, &frame.assets.images, handle, color)?;
                }
            }
        }
        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        self.game_groups.prepare(
            device,
            textures,
            &self.materials,
            &self.game_materials,
            materials,
        )?;
        self.materials.prepare(
            device,
            textures.images,
            textures.targets,
            ranges.map(|draw| draw.pass.material.maps),
        )?;
        Ok(prepared)
    }

    /// Draws the main view. `farther` draws the other transparent draws that are farther than a
    /// view depth, and tells if it drew one. Pass3D calls it before each transparent mesh and
    /// then with an infinite depth, so all transparent draws go far to near in one list, as the
    /// Bevy `Transparent3d` phase.
    pub(crate) fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw_ranges: &[MeshDrawRange],
        forward_bg: Option<&wgpu::BindGroup>,
        samples: Msaa,
        farther: impl FnMut(&mut wgpu::RenderPass<'_>, f32) -> bool,
    ) {
        self.draw_view(
            rpass,
            draw_ranges,
            farther,
            ViewDraw {
                buffers: &self.main,
                pipelines: &self.pipelines,
                lighting: &self.lighting.group,
                forward: forward_bg,
                samples,
                sky: Some(SkyViewTarget::Scene),
                texture: false,
            },
        );
    }

    /// Draws a texture view. `farther` works as in `draw`.
    pub(crate) fn draw_texture(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        view: &PreparedTextureView,
        forward: Option<&wgpu::BindGroup>,
        farther: impl FnMut(&mut wgpu::RenderPass<'_>, f32) -> bool,
    ) {
        self.draw_view(
            rpass,
            &view.ranges,
            farther,
            ViewDraw {
                buffers: &self.views[&view.entity],
                pipelines: self.texture_pipelines.as_ref().unwrap_or(&self.pipelines),
                lighting: &self.lighting.texture_group,
                forward,
                samples: Msaa::Off,
                sky: (view.clear == CameraClear::Sky)
                    .then_some(SkyViewTarget::Texture(view.entity)),
                texture: true,
            },
        );
    }

    fn draw_view(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw_ranges: &[MeshDrawRange],
        mut farther: impl FnMut(&mut wgpu::RenderPass<'_>, f32) -> bool,
        view: ViewDraw<'_>,
    ) {
        if let Some(target) = view.sky {
            self.sky.draw(
                rpass,
                (view.samples, SkyDepth::Tested),
                target,
                view.forward,
            );
        }
        let bind_view = |rpass: &mut wgpu::RenderPass<'_>| {
            if let Some(bg) = view.forward {
                rpass.set_bind_group(1, bg, &[]);
            }
            rpass.set_bind_group(2, view.lighting, &[]);
            rpass.set_vertex_buffer(1, view.buffers.instance_buf.slice(..));
        };
        bind_view(rpass);
        for draw in draw_ranges.iter().filter(|draw| draw.pass.visible) {
            if draw.pass.transparent && farther(rpass, draw.depth) {
                bind_view(rpass);
            }
            let pbr = self
                .material_pipelines(draw.pass.material.game, view.texture)
                .unwrap_or(&view.pipelines.pbr);
            rpass.set_pipeline(
                pbr[usize::from(draw.joint_offset.is_some())][usize::from(draw.pass.transparent)]
                    [draw.pass.cull as usize]
                    .for_samples(view.samples),
            );
            view.buffers.scene_bindings.bind(rpass, draw.joint_offset);
            self.bind_material(rpass, draw.pass.material);
            self.draw_mesh(rpass, draw, std::iter::once(draw.instances.clone()));
        }
        farther(rpass, f32::INFINITY);
    }

    #[cfg(all(test, feature = "shader-composer"))]
    pub(crate) fn sky_light_generations(&self) -> u32 {
        self.sky_light.generations
    }

    pub(crate) fn update_sky_light(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.sky_light.update(encoder);
    }

    fn draw_mesh(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw: &MeshDrawRange,
        ranges: impl IntoIterator<Item = std::ops::Range<u32>>,
    ) {
        if let Some(gpu_mesh) = self.meshes.get(draw.mesh) {
            rpass.set_vertex_buffer(0, gpu_mesh.vb.slice(..));
            if draw.joint_offset.is_some() {
                let skin = gpu_mesh
                    .skin
                    .as_ref()
                    .expect("a prepared skin draw has a skin vertex buffer");
                rpass.set_vertex_buffer(2, skin.buffer.slice(..));
            }
            rpass.set_index_buffer(gpu_mesh.ib.slice(..), gpu_mesh.index_format);
            for range in ranges {
                rpass.draw_indexed(0..gpu_mesh.index_count, 0, range);
            }
        }
    }
}

#[cfg(test)]
mod tests;
