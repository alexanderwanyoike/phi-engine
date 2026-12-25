use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use phi_asset::{Assets, Handle};
use phi_core::{Color, Vec3};
use phi_render::{MaterialShaderLayout, RenderLevel, SunDesc};
use phi_scene::{CubeMap, Environment, GameMaterial, MaterialParams, SkyLightFile, TextureLink};
use wgpu::util::DeviceExt;

use crate::{fragment_uniform, sky_view::SkyView};

mod cube;
mod file_cubes;
use cube::{last_mip, roughness_for_mip, CubeFace, FaceTarget, LightCube};
use file_cubes::{FileCubes, FileKey};

const SAMPLES: u32 = 64;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FaceUniform {
    direction: [f32; 4],
    right: [f32; 4],
    down: [f32; 4],
    roughness: f32,
    samples: u32,
    padding: [u32; 2],
}

/// What the light cubes of a game sky show: its material, the asset version, the params and the
/// versions of the param images.
#[derive(Clone, PartialEq)]
pub(crate) struct GameSkyKey {
    pub(crate) material: Handle<GameMaterial>,
    pub(crate) version: Option<u32>,
    pub(crate) params: Arc<MaterialParams<TextureLink>>,
    pub(crate) images: Vec<Option<u32>>,
}

/// The game sky of the frame, when its pipelines are ready.
pub(crate) struct GameSkyLight<'a> {
    pub(crate) pipeline: &'a wgpu::RenderPipeline,
    pub(crate) params: Option<&'a wgpu::BindGroup>,
    pub(crate) key: &'a GameSkyKey,
}

/// The sky light file of the frame and the loaded cubes.
pub(crate) struct FileSkyLight<'a> {
    pub(crate) file: &'a SkyLightFile<Handle<CubeMap>>,
    pub(crate) cubes: &'a Assets<CubeMap>,
}

/// The sky that the next `update` draws into the source faces.
enum SourceSky {
    Gradient,
    Game(wgpu::RenderPipeline, Option<wgpu::BindGroup>),
}

#[derive(Clone, PartialEq)]
struct SkyKey {
    zenith: Color,
    horizon: Color,
    glow: Color,
    game: Option<GameSkyKey>,
    /// The engine cannot know if a game sky draws the sun, which is in the space of the sky. The
    /// gradient is the same all around Y, so its key has no turn.
    turn: f32,
}

impl SkyKey {
    fn new(env: &Environment, game: Option<&GameSkyKey>) -> Self {
        Self {
            zenith: env.sky_zenith,
            horizon: env.sky_horizon,
            glow: env.sky_horizon_glow,
            game: game.cloned(),
            turn: game.map_or(0.0, |_| crate::sky_turn::sky_turn(env)),
        }
    }

    fn scale(&self) -> f32 {
        let max = |color: Color| color.r.max(color.g).max(color.b).max(0.0);
        (max(self.zenith).max(max(self.horizon)) + max(self.glow)).max(1.0)
    }
}

struct FilterPipelines {
    sky: wgpu::RenderPipeline,
    diffuse: wgpu::RenderPipeline,
    specular: wgpu::RenderPipeline,
}

struct SkyMaps {
    source: LightCube,
    diffuse: LightCube,
    specular: LightCube,
    source_faces: Vec<FaceTarget>,
    diffuse_faces: Vec<FaceTarget>,
    specular_faces: Vec<FaceTarget>,
}

pub(crate) struct SkyLight {
    maps: SkyMaps,
    filters: FilterPipelines,
    sampler: wgpu::Sampler,
    /// The `SkyView` of each source face, in the order of `maps.source_faces`.
    source_views: Vec<wgpu::Buffer>,
    source_group: wgpu::BindGroup,
    key: Option<SkyKey>,
    last_mip: u32,
    /// Set by `prepare` when the key changes, so `update` draws the sky that `prepare` saw.
    pending: Option<SourceSky>,
    /// The sky light file of the last frame, also when its cubes did not upload, so that a
    /// cube that is too wide logs its error one time.
    file_key: Option<FileKey>,
    /// The cubes of the sky light file of the frame. They take the place of the drawn cubes.
    file: Option<FileCubes>,
    binding_version: u32,
    #[cfg(test)]
    pub(super) generations: u32,
}

impl SkyLight {
    pub(crate) fn new(
        device: &wgpu::Device,
        level: RenderLevel,
        filter_source: &str,
        sky_source: &str,
    ) -> Self {
        let (size, format) = cube_size_and_format(level);
        let last_mip = last_mip(size);
        let face_layout = fragment_uniform::layout(device, "phi_sky_face_layout");
        let sky_view_layout = fragment_uniform::layout(device, "phi_sky_light_view_layout");
        let source_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_sky_source_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: cube_texture_binding(),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let source = LightCube::new(device, size, 1, format);
        let diffuse = LightCube::new(device, size, 1, format);
        let specular = LightCube::new(device, size, last_mip + 1, format);
        let (source_faces, source_views) = source_targets(device, &sky_view_layout, &source);
        let maps = SkyMaps {
            source_faces,
            diffuse_faces: targets(device, &face_layout, &diffuse, 1, 0),
            specular_faces: targets(device, &face_layout, &specular, last_mip + 1, last_mip),
            source,
            diffuse,
            specular,
        };
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("phi_sky_cube_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let source_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_sky_source"),
            layout: &source_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&maps.source.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_sky_cube_filter"),
            source: wgpu::ShaderSource::Wgsl(filter_source.into()),
        });
        let sky_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_sky_light_shader"),
            source: wgpu::ShaderSource::Wgsl(sky_source.into()),
        });
        let sky_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_sky_cube_layout"),
            bind_group_layouts: &[Some(&sky_view_layout)],
            immediate_size: 0,
        });
        let filter_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_sky_prefilter_layout"),
            bind_group_layouts: &[Some(&face_layout), None, Some(&source_layout)],
            immediate_size: 0,
        });
        let filters = FilterPipelines {
            sky: face_pipeline(
                device,
                (&sky_shader, "vs_sky", "fs_sky_light"),
                &sky_pipeline_layout,
                format,
            ),
            diffuse: face_pipeline(
                device,
                (&shader, "vs_main", "fs_diffuse"),
                &filter_layout,
                format,
            ),
            specular: face_pipeline(
                device,
                (&shader, "vs_main", "fs_specular"),
                &filter_layout,
                format,
            ),
        };
        Self {
            maps,
            filters,
            sampler,
            source_views,
            source_group,
            key: None,
            last_mip,
            pending: None,
            file_key: None,
            file: None,
            binding_version: 0,
            #[cfg(test)]
            generations: 0,
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        environment: &Environment,
        sun: &SunDesc,
        game: Option<GameSkyLight<'_>>,
        file: Option<FileSkyLight<'_>>,
    ) -> [f32; 4] {
        let intensity = if environment.sky_light_intensity.is_finite() {
            environment.sky_light_intensity.max(0.0)
        } else {
            0.0
        };
        let rotation = environment.sky_light_rotation;
        let (sin, cos) = if rotation.is_finite() {
            rotation.sin_cos()
        } else {
            (0.0, 1.0)
        };
        self.prepare_file(device, queue, file);
        if let Some(file) = &self.file {
            return [intensity, sin, cos, file.last_mip as f32];
        }
        let key = SkyKey::new(environment, game.as_ref().map(|game| game.key));
        let scale = key.scale();
        if intensity > 0.0 && self.key.as_ref() != Some(&key) {
            self.key = Some(key);
            self.pending = Some(game.map_or(SourceSky::Gradient, |game| {
                SourceSky::Game(game.pipeline.clone(), game.params.cloned())
            }));
            // A texel of a left-handed cube shows the sky of its direction with Z turned, as
            // `cube_direction` in ibl_sampling.wesl samples it.
            let sky = |cube: Vec3| Vec3::new(cube.x, cube.y, -cube.z);
            for (index, buffer) in self.source_views.iter().enumerate() {
                let face = CubeFace::at(index);
                let view = SkyView::face(
                    [sky(face.direction), sky(face.right), sky(face.down)],
                    environment,
                    sun,
                    scale,
                );
                queue.write_buffer(buffer, 0, bytemuck::bytes_of(&view));
            }
        }
        [intensity * scale, sin, cos, self.last_mip as f32]
    }

    /// Uploads the cubes of a new sky light file. A file whose cubes have not loaded, or failed
    /// to load, leaves the drawn cubes.
    fn prepare_file(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        file: Option<FileSkyLight<'_>>,
    ) {
        let key = file
            .as_ref()
            .and_then(|file| FileCubes::key(file.file, file.cubes));
        if key == self.file_key {
            return;
        }
        self.file_key = key;
        self.file = file
            .zip(key)
            .and_then(|(file, key)| FileCubes::upload(device, queue, key, file.cubes));
        self.binding_version = self.binding_version.wrapping_add(1);
    }

    /// Changes when `sample_entries` gives other cubes, so that the bind groups that hold them
    /// are made again.
    pub(crate) fn binding_version(&self) -> u32 {
        self.binding_version
    }

    pub(crate) fn sample_entries(&self) -> [wgpu::BindGroupEntry<'_>; 3] {
        let (diffuse, specular) = match &self.file {
            Some(file) => (&file.diffuse, &file.specular),
            None => (&self.maps.diffuse.view, &self.maps.specular.view),
        };
        [
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(diffuse),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::TextureView(specular),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::Sampler(&self.sampler),
            },
        ]
    }

    pub(crate) fn sample_layout_entries() -> [wgpu::BindGroupLayoutEntry; 3] {
        let texture = cube_texture_binding();
        [
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: texture,
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 3,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: texture,
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ]
    }

    /// Draws the cubes again when `prepare` found a new key.
    pub(crate) fn update(&mut self, encoder: &mut wgpu::CommandEncoder) {
        let Some(source) = self.pending.take() else {
            return;
        };
        #[cfg(test)]
        {
            self.generations += 1;
        }
        let (sky, params) = match &source {
            SourceSky::Gradient => (&self.filters.sky, None),
            SourceSky::Game(pipeline, params) => (pipeline, params.as_ref()),
        };
        for target in &self.maps.source_faces {
            draw_face(
                encoder,
                target,
                sky,
                params.map(|params| (MaterialShaderLayout::GROUP, params)),
            );
        }
        for target in &self.maps.diffuse_faces {
            draw_face(
                encoder,
                target,
                &self.filters.diffuse,
                Some((2, &self.source_group)),
            );
        }
        for target in &self.maps.specular_faces {
            draw_face(
                encoder,
                target,
                &self.filters.specular,
                Some((2, &self.source_group)),
            );
        }
    }
}

/// The size and format of the light cubes of a level.
pub(crate) fn cube_size_and_format(level: RenderLevel) -> (u32, wgpu::TextureFormat) {
    match level {
        RenderLevel::Full => (128, wgpu::TextureFormat::Rgba16Float),
        _ => (64, wgpu::TextureFormat::Rgba8Unorm),
    }
}

fn cube_texture_binding() -> wgpu::BindingType {
    wgpu::BindingType::Texture {
        sample_type: wgpu::TextureSampleType::Float { filterable: true },
        view_dimension: wgpu::TextureViewDimension::Cube,
        multisampled: false,
    }
}

fn targets(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    map: &LightCube,
    mip_count: u32,
    last: u32,
) -> Vec<FaceTarget> {
    let mut targets = Vec::new();
    for mip in 0..mip_count {
        for index in 0..6 {
            let face = CubeFace::at(index);
            let vector = |v: Vec3| v.extend(0.0).to_array();
            let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("phi_sky_filter_face"),
                contents: bytemuck::bytes_of(&FaceUniform {
                    direction: vector(face.direction),
                    right: vector(face.right),
                    down: vector(face.down),
                    roughness: roughness_for_mip(mip, last),
                    samples: SAMPLES,
                    padding: [0; 2],
                }),
                usage: wgpu::BufferUsages::UNIFORM,
            });
            targets.push(FaceTarget {
                view: map.face_view(index as u32, mip),
                group: fragment_uniform::group(device, layout, &buffer),
            });
        }
    }
    targets
}

/// The source faces of the sky, each with its own `SkyView` buffer.
fn source_targets(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    map: &LightCube,
) -> (Vec<FaceTarget>, Vec<wgpu::Buffer>) {
    (0..6)
        .map(|index| {
            let buffer = SkyView::buffer(device, "phi_sky_light_view");
            let target = FaceTarget {
                view: map.face_view(index, 0),
                group: fragment_uniform::group(device, layout, &buffer),
            };
            (target, buffer)
        })
        .unzip()
}

/// A pipeline that draws one cube face with no depth.
pub(crate) fn face_pipeline(
    device: &wgpu::Device,
    (module, vertex, entry): (&wgpu::ShaderModule, &str, &str),
    layout: &wgpu::PipelineLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(entry),
        layout: Some(layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some(vertex),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(entry),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    })
}

fn draw_face(
    encoder: &mut wgpu::CommandEncoder,
    target: &FaceTarget,
    pipeline: &wgpu::RenderPipeline,
    extra: Option<(u32, &wgpu::BindGroup)>,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("phi_sky_cube_face"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &target.view,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &target.group, &[]);
    if let Some((index, group)) = extra {
        pass.set_bind_group(index, group, &[]);
    }
    pass.draw(0..3, 0..1);
}

#[cfg(test)]
mod cube_tests;
#[cfg(test)]
mod file_cubes_tests;
