//! The rays of the sky template, read from the GPU. A probe hook writes the parts of the ray
//! above zero, and a second draw writes the parts below zero, so no bit of the ray is lost.

use std::borrow::Cow;

use phi_core::{Vec3, World};
use phi_render::{FrameDesc, RenderLevel};
use wesl::{
    resolver::{FileResolver, Resolver},
    syntax::{ModulePath, PathOrigin},
};

use super::{fixture, Gpu, OldFace, FACES, SHADERS};
use crate::sky_view::SkyView;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;
// An odd size puts a pixel centre on the centre of the view.
const VIEW_SIZE: u32 = 3;
const FACE_SIZE: u32 = 8;

/// The engine shaders, with a probe in place of the built-in sky hook.
struct ProbeResolver {
    files: FileResolver,
    hook: String,
}

impl Resolver for ProbeResolver {
    fn resolve_source<'a>(
        &'a self,
        path: &ModulePath,
    ) -> Result<Cow<'a, str>, wesl::error::ResolveError> {
        if path.components == ["material", "sky_hook"] {
            return Ok(Cow::Borrowed(&self.hook));
        }
        self.files.resolve_source(path)
    }
}

/// The sky template with a hook that returns `max(sign * ray, 0)`.
fn probe_template(sign: &str) -> String {
    let hook = format!(
        "import super::super::sky::SkyInput;
fn hook_sky(input: SkyInput) -> vec3<f32> {{
    return max({sign}input.ray, vec3<f32>(0.0));
}}"
    );
    let mut compiler = wesl::Compiler::default().with_resolver(ProbeResolver {
        files: FileResolver::new(SHADERS),
        hook,
    });
    compiler.options.features.set("full_level", true);
    let path = ModulePath::new(
        PathOrigin::Absolute,
        vec!["material".to_owned(), "sky".to_owned()],
    );
    compiler.compile_module(&path).unwrap().to_string()
}

/// The old light fixture with fragments that return `max(sign * direction(uv), 0)`.
fn probe_old_light() -> String {
    format!(
        "{}
@fragment
fn fs_positive(in: VertexOut) -> @location(0) vec4<f32> {{
    return vec4<f32>(max(direction(in.uv), vec3<f32>(0.0)), 1.0);
}}

@fragment
fn fs_negative(in: VertexOut) -> @location(0) vec4<f32> {{
    return vec4<f32>(max(-direction(in.uv), vec3<f32>(0.0)), 1.0);
}}
",
        fixture("old_sky_light", RenderLevel::Full)
    )
}

/// Joins the parts above and below zero of each ray. One of the parts is zero, so the
/// subtraction is exact.
fn rays(positive: &[u8], negative: &[u8]) -> Vec<Vec3> {
    let positive: &[[f32; 4]] = bytemuck::cast_slice(positive);
    let negative: &[[f32; 4]] = bytemuck::cast_slice(negative);
    positive
        .iter()
        .zip(negative)
        .map(|(above, below)| {
            Vec3::new(above[0], above[1], above[2]) - Vec3::new(below[0], below[1], below[2])
        })
        .collect()
}

fn view_rays(gpu: &Gpu, position: Vec3, target: Vec3) -> Vec<Vec3> {
    let mut frame = FrameDesc::extract(&World::new());
    frame.camera_3d.position = position;
    frame.camera_3d.target = target;
    let view = SkyView::view(&frame.camera_3d, 1.0, &frame);
    let (layout, group) = gpu.uniform(bytemuck::bytes_of(&view));
    let draw = |sign| {
        gpu.draw(
            &probe_template(sign),
            "vs_sky",
            "fs_sky",
            &[(&layout, &group)],
            FORMAT,
            VIEW_SIZE,
            VIEW_SIZE,
        )
    };
    rays(&draw(""), &draw("-"))
}

fn centre(rays: &[Vec3]) -> Vec3 {
    rays[(VIEW_SIZE * VIEW_SIZE / 2) as usize]
}

#[test]
fn the_centre_ray_of_a_view_is_the_camera_forward_after_a_turn() {
    let gpu = Gpu::new(RenderLevel::Full);
    let position = Vec3::new(3.0, 2.0, 5.0);

    for target in [Vec3::new(0.0, 1.0, -2.0), Vec3::new(9.0, 4.0, 1.0)] {
        let ray = centre(&view_rays(&gpu, position, target));

        let forward = (target - position).normalize();
        assert!(ray.abs_diff_eq(forward, 1e-4), "{ray} is not {forward}");
    }
}

#[test]
fn a_move_of_the_camera_does_not_change_the_rays_of_a_view() {
    let gpu = Gpu::new(RenderLevel::Full);
    let (position, target) = (Vec3::new(3.0, 2.0, 5.0), Vec3::new(0.0, 1.0, -2.0));
    let moved = Vec3::new(40.0, -7.0, 12.5);

    let here = view_rays(&gpu, position, target);
    let there = view_rays(&gpu, position + moved, target + moved);

    assert_eq!(here, there);
}

#[test]
fn a_face_ray_has_the_bits_of_the_old_direction() {
    let gpu = Gpu::new(RenderLevel::Full);
    let frame = FrameDesc::extract(&World::new());
    let old_source = probe_old_light();

    for (index, (direction, right, down)) in FACES.into_iter().enumerate() {
        let vector = |v: [f32; 3]| [v[0], v[1], v[2], 0.0];
        let (old_layout, old_group) = gpu.uniform(bytemuck::bytes_of(&OldFace {
            direction: vector(direction),
            right: vector(right),
            down: vector(down),
            ..bytemuck::Zeroable::zeroed()
        }));
        let old_draw = |fragment| {
            gpu.draw(
                &old_source,
                "vs_main",
                fragment,
                &[(&old_layout, &old_group)],
                FORMAT,
                FACE_SIZE,
                FACE_SIZE,
            )
        };
        let old = rays(&old_draw("fs_positive"), &old_draw("fs_negative"));
        let view = SkyView::face(
            [direction, right, down].map(Vec3::from_array),
            &frame.environment,
            &frame.sun,
            1.0,
        );
        let (layout, group) = gpu.uniform(bytemuck::bytes_of(&view));
        let draw = |sign| {
            gpu.draw(
                &probe_template(sign),
                "vs_sky",
                "fs_sky_light",
                &[(&layout, &group)],
                FORMAT,
                FACE_SIZE,
                FACE_SIZE,
            )
        };

        let new = rays(&draw(""), &draw("-"));

        let bits = |rays: &[Vec3]| -> Vec<[u32; 3]> {
            rays.iter()
                .map(|ray| ray.to_array().map(f32::to_bits))
                .collect()
        };
        assert_eq!(bits(&new), bits(&old), "face {index}");
    }
}
