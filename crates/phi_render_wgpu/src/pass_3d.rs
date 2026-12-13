use crate::mesh_store::MeshStore;
use bytemuck::{Pod, Zeroable};
use phi_render::{
    FrameDesc, LightList, RenderLevel, SkinningWarnings, ViewCamera, ViewDesc, MAX_FRAME_LIGHTS,
};

use crate::ambient_occlusion::AoPass;
use crate::frame_textures::FrameTextures;
use crate::lighting_bindings::LightingBindings;
use crate::material_bindings::MaterialBindings;
use crate::sampled_pipeline::SampledPipeline;
use crate::shadow_pass::ShadowPass;
use crate::sky_light::SkyLight;
use crate::{ImageColorSpace, RenderError};
use phi_core::Entity;
use phi_render::Msaa;
use phi_scene::{CameraClear, TextureLink};
use std::collections::HashMap;
use view_resources::ViewResources;

use crate::local_light_gpu::LocalLightGpu;

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub(crate) use crate::mesh_draw::MeshDrawRange;
use crate::mesh_draw::{MeshBatches, MeshViewFilter};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SkyUniform {
    zenith: [f32; 4],
    horizon: [f32; 4],
    horizon_glow: [f32; 4],
    inverse_camera: [[f32;4];4],
    eye: [f32;4],
    procedural: u32,
    padding: [u32; 3],
}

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
    fog_density: f32,
    cel_lighting: u32,
    padding: [u32; 2],
    sky_light: [f32; 4],
    view_size: [f32; 4],
}

/// Forward PBR pass for both GPU levels.
pub struct Pass3D {
    sky_buf: wgpu::Buffer,
    sky_layout: wgpu::BindGroupLayout,
    remote_skies: HashMap<Entity, (wgpu::Buffer, wgpu::BindGroup)>,
    sky_bg: wgpu::BindGroup,
    pipelines: ForwardPipelines,
    texture_pipelines: Option<ForwardPipelines>,
    sky_light: SkyLight,

    main: ViewResources,
    views: HashMap<Entity, ViewResources>,
    lights_buf: wgpu::Buffer,
    shadows: ShadowPass,
    lighting: LightingBindings,
    materials: MaterialBindings,
    ao: Option<AoPass>,
    level: RenderLevel,

    meshes: MeshStore,
    skin_warnings: SkinningWarnings,
}

mod constructor;
mod view_resources;

struct ForwardPipelines {
    sky: SampledPipeline,
    pbr: [[[SampledPipeline; 3]; 2]; 2],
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
    sky: Option<&'a wgpu::BindGroup>,
}

impl Pass3D {
    #[cfg(test)]
    pub(crate) fn texture_view_count(&self) -> usize {
        self.views.len()
    }

    pub(crate) fn retain_texture_views(&mut self, views: &[ViewDesc]) {
        self.remote_skies.retain(|entity, _| views.iter().any(|view| view.entity == *entity));
        self.views.retain(|entity, _| {
            views
                .iter()
                .any(|view| view.entity == *entity && matches!(view.camera, ViewCamera::ThreeD(_)))
        });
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

        let sky = SkyUniform {
                zenith: environment.sky_zenith.to_array(),
                horizon: environment.sky_horizon.to_array(),
                horizon_glow: environment.sky_horizon_glow.to_array(),
                inverse_camera: cam.projection(aspect).view_projection().inverse().to_cols_array_2d(),
                eye: [cam.position.x,cam.position.y,cam.position.z,1.0],
                procedural: environment.procedural_sky.into(),
                padding: [0; 3],
            };
        queue.write_buffer(&self.sky_buf, 0, bytemuck::bytes_of(&sky));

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
            fog_density: environment.fog_density,
            cel_lighting: frame.graphics.cel_lighting.into(),
            padding: [0; 2],
            sky_light: self.sky_light.prepare(queue, environment),
            view_size: [size.0 as f32, size.1 as f32, 0.0, 0.0],
        };
        let light_lists = LightList::for_frame(frame);
        let batches = MeshBatches::prepare(
            frame,
            &self.meshes,
            view,
            &light_lists,
            &mut self.skin_warnings,
            MeshViewFilter {
                mask: cam.layer_mask,
                include_shadow_casters: self.shadows.slot_count() > 0,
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
        for view in &frame.views {
            let ViewCamera::ThreeD(camera) = view.camera else {
                continue;
            };
            let (width, height) = textures.targets.get(view.target)?.size();
            let projection = match camera.projection(width as f32 / height as f32) {
                Ok(projection) => projection,
                Err(error) => {
                    tracing::warn!(entity = ?view.entity, %error, "Skip texture camera");
                    continue;
                }
            };
            let batches = MeshBatches::prepare(
                frame,
                &self.meshes,
                projection.view,
                &light_lists,
                &mut self.skin_warnings,
                MeshViewFilter {
                    mask: camera.camera.layer_mask,
                    include_shadow_casters: false,
                },
                |index, mesh| !textures.feedback.skip_mesh(frame, view, index, mesh),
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
                view_size: [width as f32, height as f32, 0.0, 0.0],
                ..uniform
            };
            if camera.clear == CameraClear::Sky {
                let (buffer, _) = self.remote_skies.entry(view.entity).or_insert_with(|| {
                    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("texture sky"),
                        size: self.sky_buf.size(),
                        usage: self.sky_buf.usage(),
                        mapped_at_creation: false,
                    });
                    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("texture sky"),
                        layout: &self.sky_layout,
                        entries: &[wgpu::BindGroupEntry {binding: 0, resource: buffer.as_entire_binding()}],
                    });
                    (buffer, group)
                });
                let remote = SkyUniform {
                    inverse_camera: camera.camera.projection(width as f32 / height as f32).view_projection().inverse().to_cols_array_2d(),
                    eye: uniform.camera_pos,
                    ..sky
                };
                queue.write_buffer(buffer, 0, bytemuck::bytes_of(&remote));
            }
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

        let ranges = prepared
            .main
            .iter()
            .chain(prepared.textures.values().flat_map(|view| &view.ranges))
            .filter(|draw| draw.pass.visible);
        for range in ranges.clone() {
            for link in [range.pass.maps.base, range.pass.maps.emissive]
                .into_iter()
                .flatten()
            {
                let TextureLink::Image(handle) = link else {
                    continue;
                };
                textures.images.upload(
                    device,
                    queue,
                    &frame.assets.images,
                    handle,
                    ImageColorSpace::Srgb,
                )?;
            }
        }
        self.materials.prepare(
            device,
            textures.images,
            textures.targets,
            ranges.map(|draw| draw.pass.maps),
        )?;
        Ok(prepared)
    }

    pub fn draw(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw_ranges: &[MeshDrawRange],
        forward_bg: Option<&wgpu::BindGroup>,
        samples: Msaa,
    ) {
        self.draw_view(
            rpass,
            draw_ranges,
            ViewDraw {
                buffers: &self.main,
                pipelines: &self.pipelines,
                lighting: &self.lighting.group,
                forward: forward_bg,
                samples,
                sky: Some(&self.sky_bg),
            },
        );
    }

    pub(crate) fn draw_texture(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        view: &PreparedTextureView,
        forward: Option<&wgpu::BindGroup>,
    ) {
        self.draw_view(
            rpass,
            &view.ranges,
            ViewDraw {
                buffers: &self.views[&view.entity],
                pipelines: self.texture_pipelines.as_ref().unwrap_or(&self.pipelines),
                lighting: &self.lighting.texture_group,
                forward,
                samples: Msaa::Off,
                sky: (view.clear == CameraClear::Sky).then(|| &self.remote_skies[&view.entity].1),
            },
        );
    }

    fn draw_view(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw_ranges: &[MeshDrawRange],
        view: ViewDraw<'_>,
    ) {
        if let Some(sky) = view.sky {
            rpass.set_pipeline(view.pipelines.sky.for_samples(view.samples));
            rpass.set_bind_group(0, sky, &[]);
            if let Some(bg) = view.forward {
                rpass.set_bind_group(1, bg, &[]);
            }
            rpass.draw(0..3, 0..1);
        }
        if let Some(bg) = view.forward {
            rpass.set_bind_group(1, bg, &[]);
        }
        rpass.set_bind_group(2, view.lighting, &[]);
        rpass.set_vertex_buffer(1, view.buffers.instance_buf.slice(..));
        for draw in draw_ranges.iter().filter(|draw| draw.pass.visible) {
            rpass.set_pipeline(
                view.pipelines.pbr[usize::from(draw.joint_offset.is_some())]
                    [usize::from(draw.pass.transparent)][draw.pass.cull as usize]
                    .for_samples(view.samples),
            );
            view.buffers.scene_bindings.bind(rpass, draw.joint_offset);
            self.materials.bind(rpass, draw.pass.maps);
            self.draw_mesh(rpass, draw, std::slice::from_ref(&draw.instances));
        }
    }

    pub(crate) fn draw_shadow(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        draw_ranges: &[MeshDrawRange],
    ) {
        if let Some(mut pass) = self.shadows.begin(encoder) {
            for index in 0..self.shadows.slot_count() {
                self.shadows.set_slot(&mut pass, index);
                pass.set_vertex_buffer(1, self.main.instance_buf.slice(..));
                for draw in draw_ranges.iter().filter(|draw| !draw.casters.is_empty()) {
                    self.shadows.bind_draw(&mut pass, index, draw.joint_offset);
                    self.draw_mesh(&mut pass, draw, &draw.casters);
                }
            }
        }
    }

    pub(crate) fn update_sky_light(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.sky_light.update(encoder);
    }

    pub(crate) fn draw_ao(&self, encoder: &mut wgpu::CommandEncoder, ranges: &[MeshDrawRange]) {
        if let Some(ao) = &self.ao {
            if let Some(mut pass) = ao.begin(encoder) {
                pass.set_vertex_buffer(1, self.main.instance_buf.slice(..));
                for draw in ranges
                    .iter()
                    .filter(|draw| draw.pass.visible && !draw.pass.transparent)
                {
                    if let Some(pipeline) =
                        ao.prepass_pipeline(draw.pass.cull, draw.joint_offset.is_some())
                    {
                        pass.set_pipeline(pipeline);
                        self.main.scene_bindings.bind(&mut pass, draw.joint_offset);
                        self.materials.bind(&mut pass, draw.pass.maps);
                        self.draw_mesh(&mut pass, draw, std::slice::from_ref(&draw.instances));
                    }
                }
            }
            ao.compute(encoder);
        }
    }

    fn draw_mesh(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw: &MeshDrawRange,
        ranges: &[std::ops::Range<u32>],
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
                rpass.draw_indexed(0..gpu_mesh.index_count, 0, range.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Scene3DUniform;

    #[test]
    fn the_scene_uniform_has_the_size_of_the_shader_struct() {
        let module = wgpu::naga::front::wgsl::parse_str(include_str!(concat!(
            env!("OUT_DIR"),
            "/pbr3d-standard.wgsl"
        )))
        .expect("the 3D shader parses");
        let (_, scene) = module
            .global_variables
            .iter()
            .find(|(_, variable)| variable.name.as_deref() == Some("scene"))
            .expect("the 3D shader has the scene uniform");
        let size = module.types[scene.ty].inner.size(module.to_ctx());
        assert_eq!(size as usize, std::mem::size_of::<Scene3DUniform>());
    }
}
