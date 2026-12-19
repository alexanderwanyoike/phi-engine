//! The gradient sky hook gives the same bytes as the old sky shaders, for the 3D view and for
//! each face of the sky light cube.

use std::{fs, path::Path};

use bytemuck::{Pod, Zeroable};
use phi_core::Vec3;
use phi_render::{FrameDesc, RenderLevel};
use wesl::syntax::{ModulePath, PathOrigin};
use wgpu::util::DeviceExt;

use crate::{gpu, sky_view::SkyView, RenderCaps};

const SHADERS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/shaders");
const VIEW_WIDTH: u32 = 96;
const VIEW_HEIGHT: u32 = 64;
const ZENITH: [f32; 4] = [0.2, 0.4, 1.6, 1.0];
const HORIZON: [f32; 4] = [1.2, 0.8, 0.5, 1.0];
const GLOW: [f32; 4] = [0.9, 0.5, 0.2, 1.0];
const LIGHT_SCALE: f32 = 2.5;
// The six faces of the sky light cube, in the order of sky_light/cube.rs.
const FACES: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
    ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, -1.0, 0.0]),
    ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]),
    ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
    ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
    ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
];

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct OldSky {
    zenith: [f32; 4],
    horizon: [f32; 4],
    glow: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct OldFace {
    direction: [f32; 4],
    right: [f32; 4],
    down: [f32; 4],
    roughness: f32,
    samples: u32,
    padding: [u32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct OldLightSky {
    zenith: [f32; 4],
    horizon: [f32; 4],
    glow: [f32; 4],
    scale: [f32; 4],
}

/// A frame with the sky colours of the test.
fn frame() -> FrameDesc {
    let mut frame = FrameDesc::extract(&phi_core::World::new());
    let colour = |[r, g, b, a]: [f32; 4]| phi_core::Color::rgba(r, g, b, a);
    frame.environment.sky_zenith = colour(ZENITH);
    frame.environment.sky_horizon = colour(HORIZON);
    frame.environment.sky_horizon_glow = colour(GLOW);
    frame
}

/// An old sky shader, kept as a test fixture. The test compiles it as `build.rs` compiles the
/// engine shaders, so the fixtures do not go into the engine builds.
fn fixture(name: &str, level: RenderLevel) -> String {
    let mut compiler = wesl::Compiler::default();
    compiler
        .options
        .features
        .set("full_level", level == RenderLevel::Full);
    let path = ModulePath::new(
        PathOrigin::Absolute,
        vec!["test_fixtures".to_owned(), name.to_owned()],
    );
    compiler
        .compile_module(Path::new(SHADERS), &path)
        .unwrap()
        .to_string()
}

fn shader(name: &str, level: RenderLevel) -> String {
    let level = match level {
        RenderLevel::Full => "full",
        _ => "standard",
    };
    let path = Path::new(env!("OUT_DIR")).join(format!("{name}-{level}.wgsl"));
    assert!(path.exists(), "{} is missing", path.display());
    fs::read_to_string(path).unwrap()
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
}

impl Gpu {
    fn new(level: RenderLevel) -> Self {
        let adapter = gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("headless GPU adapter");
        let caps = RenderCaps::from_adapter(adapter, Some(level)).unwrap();
        let (device, queue) = pollster::block_on(
            adapter.request_device(&gpu::device_descriptor("sky_hook_test", &caps)),
        )
        .unwrap();
        Self { device, queue }
    }

    fn uniform(&self, bytes: &[u8]) -> (wgpu::BindGroupLayout, wgpu::BindGroup) {
        let layout = self
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
        let buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytes,
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        (layout, group)
    }

    /// The tone map group of Standard, with colour grading in the scene.
    fn tone_map(&self) -> crate::tonemap_bindings::TonemapBindings {
        let floats = |values: &[f32]| values.iter().map(|value| value.to_bits()).collect();
        let mut words: Vec<u32> = floats(&[0.55, 1.12, 1.28, 0.22, 1.06]);
        words.extend([1, 1, 0]);
        words.extend::<Vec<u32>>(floats(&[VIEW_WIDTH as f32, VIEW_HEIGHT as f32, 0.3]));
        words.push(0);
        let buffer = self
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&words),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        let sampler = self.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        crate::tonemap_bindings::TonemapBindings::new(&self.device, &self.queue, &buffer, &sampler)
    }

    /// Draws one full-screen triangle and gives the bytes of the target.
    #[allow(clippy::too_many_arguments)]
    fn draw(
        &self,
        source: &str,
        vertex: &str,
        fragment: &str,
        groups: &[(&wgpu::BindGroupLayout, &wgpu::BindGroup)],
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Vec<u8> {
        let device = &self.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let layouts: Vec<_> = groups.iter().map(|(layout, _)| Some(*layout)).collect();
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &layouts,
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some(vertex),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(fragment),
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
        });
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let pixel_bytes = format.block_copy_size(None).unwrap();
        let row = (width * pixel_bytes).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            for (index, (_, group)) in groups.iter().enumerate() {
                pass.set_bind_group(index as u32, *group, &[]);
            }
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(height),
                },
            },
            texture.size(),
        );
        self.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let bytes = buffer.slice(..).get_mapped_range().unwrap().to_vec();
        bytes
            .chunks(row as usize)
            .flat_map(|line| &line[..(width * pixel_bytes) as usize])
            .copied()
            .collect()
    }
}

#[test]
fn the_gradient_hook_draws_the_bytes_of_the_old_view_sky() {
    for (level, format) in [
        (RenderLevel::Full, wgpu::TextureFormat::Rgba16Float),
        (RenderLevel::Standard, wgpu::TextureFormat::Rgba8UnormSrgb),
    ] {
        let gpu = Gpu::new(level);
        let tone_map = gpu.tone_map();
        let draw = |source: &str, vertex, fragment, uniform: &[u8]| {
            let (layout, group) = gpu.uniform(uniform);
            let mut groups = vec![(&layout, &group)];
            if level == RenderLevel::Standard {
                groups.push((&tone_map.layout, &tone_map.group));
            }
            gpu.draw(
                source,
                vertex,
                fragment,
                &groups,
                format,
                VIEW_WIDTH,
                VIEW_HEIGHT,
            )
        };
        let old = draw(
            &fixture("old_sky3d", level),
            "vs_main",
            "fs_main",
            bytemuck::bytes_of(&OldSky {
                zenith: ZENITH,
                horizon: HORIZON,
                glow: GLOW,
            }),
        );

        let new = draw(
            &shader("sky", level),
            "vs_sky",
            "fs_sky",
            bytemuck::bytes_of(&SkyView::view(
                &frame().camera_3d,
                VIEW_WIDTH as f32 / VIEW_HEIGHT as f32,
                &frame(),
            )),
        );

        assert!(old == new, "{level:?}: the view sky changed");
    }
}

#[test]
fn the_gradient_hook_draws_the_bytes_of_each_old_sky_light_face() {
    for (level, format, size) in [
        (RenderLevel::Full, wgpu::TextureFormat::Rgba16Float, 128),
        (RenderLevel::Standard, wgpu::TextureFormat::Rgba8Unorm, 64),
    ] {
        let gpu = Gpu::new(level);
        for (index, (direction, right, down)) in FACES.into_iter().enumerate() {
            let vector = |v: [f32; 3]| [v[0], v[1], v[2], 0.0];
            let (face_layout, face_group) = gpu.uniform(bytemuck::bytes_of(&OldFace {
                direction: vector(direction),
                right: vector(right),
                down: vector(down),
                ..OldFace::zeroed()
            }));
            let (sky_layout, sky_group) = gpu.uniform(bytemuck::bytes_of(&OldLightSky {
                zenith: ZENITH,
                horizon: HORIZON,
                glow: GLOW,
                scale: [LIGHT_SCALE, 0.0, 0.0, 0.0],
            }));
            let old = gpu.draw(
                &fixture("old_sky_light", level),
                "vs_main",
                "fs_sky",
                &[(&face_layout, &face_group), (&sky_layout, &sky_group)],
                format,
                size,
                size,
            );

            let frame = frame();
            let (view_layout, view_group) = gpu.uniform(bytemuck::bytes_of(&SkyView::face(
                [direction, right, down].map(Vec3::from_array),
                &frame.environment,
                &frame.sun,
                LIGHT_SCALE,
            )));
            let new = gpu.draw(
                &shader("sky", level),
                "vs_sky",
                "fs_sky_light",
                &[(&view_layout, &view_group)],
                format,
                size,
                size,
            );

            assert!(old == new, "{level:?}: sky light face {index} changed");
        }
    }
}

/// Godot's panorama coordinates of each ray: u turns from -Z to +X, v goes from up to down.
const PANORAMA: [([f32; 3], [f32; 2]); 6] = [
    ([0.0, 0.0, -1.0], [0.0, 0.5]),
    ([1.0, 0.0, 0.0], [0.25, 0.5]),
    ([0.0, 0.0, 1.0], [0.5, 0.5]),
    ([-1.0, 0.0, 0.0], [0.75, 0.5]),
    ([0.0, 1.0, -1.0], [0.0, 0.25]),
    ([0.0, -1.0, -1.0], [0.0, 0.75]),
];

#[test]
fn panorama_uv_gives_the_panorama_coordinates_of_godot() {
    let sky = include_str!("shaders/sky.wesl");
    assert!(
        sky.contains("fn panorama_uv("),
        "phi::sky has no panorama_uv"
    );
    let rays = PANORAMA
        .iter()
        .map(|([x, y, z], _)| format!("vec3<f32>({x:?}, {y:?}, {z:?})"))
        .collect::<Vec<_>>()
        .join(", ");
    let probe = format!(
        "{sky}
@vertex
fn vs_probe(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {{
    var points = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return vec4<f32>(points[index], 0.0, 1.0);
}}

@fragment
fn fs_probe(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {{
    var rays = array<vec3<f32>, {count}>({rays});
    return vec4<f32>(panorama_uv(normalize(rays[u32(position.x)])), 0.0, 1.0);
}}
",
        count = PANORAMA.len()
    );
    let gpu = Gpu::new(RenderLevel::Full);

    let bytes = gpu.draw(
        &probe,
        "vs_probe",
        "fs_probe",
        &[],
        wgpu::TextureFormat::Rgba32Float,
        PANORAMA.len() as u32,
        1,
    );

    let texels: &[[f32; 4]] = bytemuck::cast_slice(&bytes);
    for ((ray, [u, v]), texel) in PANORAMA.iter().zip(texels) {
        assert!(
            (texel[0] - u).abs() < 1e-4 && (texel[1] - v).abs() < 1e-4,
            "{ray:?} gives {texel:?}, not [{u}, {v}]"
        );
    }
}
