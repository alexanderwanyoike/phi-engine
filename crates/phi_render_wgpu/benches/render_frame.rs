//! Benchmark for 3D render prep, light list culling, shadow atlas culling, and UI text caching.
//!
//! Run with: `cargo bench -p phi_render_wgpu --bench render_frame`

use std::hint::black_box;
use std::time::Instant;

use phi_core::{Color, Mat4, Transform3D, Vec3, World};
use phi_render::{
    Camera3DDesc, FrameDesc, LightList, MeshInstanceDesc, PointLightDesc, RenderLevel,
    ShadowQuality, SpotCone, SpotLightDesc,
};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Material3D, MeshShape3D, MeshSource3D};

fn measure(label: &str, warmup: usize, rounds: usize, mut f: impl FnMut()) {
    for _ in 0..warmup {
        f();
    }
    let mut samples = Vec::with_capacity(rounds);
    for _ in 0..rounds {
        let t = Instant::now();
        f();
        samples.push(t.elapsed());
    }
    samples.sort_unstable();
    let median = samples[samples.len() / 2];
    let p90 = samples[(samples.len() * 9) / 10];
    println!(
        "  {label:<54} median {:>8.1} us | p90 {:>8.1} us",
        median.as_secs_f64() * 1e6,
        p90.as_secs_f64() * 1e6
    );
}

fn build_scene(mesh_count: usize, point_lights: usize, spot_lights: usize) -> FrameDesc {
    let mut frame = FrameDesc::extract(&World::new());
    frame.graphics.shadow_quality = ShadowQuality::High;
    frame.sun.shadows = true;
    frame.sun.intensity = 2.0;
    frame.sun.direction = Vec3::new(-0.5, -1.0, -0.4).normalize();
    frame.camera_3d = Camera3DDesc {
        position: Vec3::new(0.0, 8.0, 22.0),
        target: Vec3::new(0.0, 1.0, 0.0),
        up: Vec3::Y,
        fov_y_degrees: 50.0,
        near: 0.1,
        far: 120.0,
    };

    // Spread meshes over a large 120x120 arena so ~85% are outside camera / local light frustums.
    let side = (mesh_count as f32).sqrt().ceil() as usize;
    let half = (side as f32) * 0.5;
    for i in 0..mesh_count {
        let gx = ((i % side) as f32 - half) * 4.5;
        let gz = ((i / side) as f32 - half) * 4.5;
        let shape = match i % 3 {
            0 => MeshShape3D::Cube,
            1 => MeshShape3D::Sphere,
            _ => MeshShape3D::Cylinder,
        };
        let t = Transform3D::from_xyz(gx, 1.0, gz);
        frame.meshes.push(MeshInstanceDesc {
            mesh: MeshSource3D::Shape(shape),
            transform: Mat4::from_scale_rotation_translation(t.scale, t.rotation, t.position),
            material: Material3D {
                albedo: Color::rgb(0.7, 0.72, 0.78),
                roughness: 0.5,
                metallic: 0.1,
                ..Default::default()
            },
            not_shadow_caster: false,
            not_shadow_receiver: false,
        });
    }

    for i in 0..point_lights {
        let angle = (i as f32) * std::f32::consts::TAU / (point_lights.max(1) as f32);
        let radius = if i < 2 { 10.0 } else { 32.0 };
        frame.point_lights.push(PointLightDesc {
            position: Vec3::new(angle.cos() * radius, 3.5, angle.sin() * radius),
            color: Color::rgb(1.0, 0.85, 0.6),
            intensity: 20.0,
            radius: 12.0,
            shadows: i < 2,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 0.05,
        });
    }

    for i in 0..spot_lights {
        let angle = (i as f32) * std::f32::consts::TAU / (spot_lights.max(1) as f32);
        let radius = if i < 2 { 12.0 } else { 35.0 };
        frame.spot_lights.push(SpotLightDesc {
            position: Vec3::new(angle.cos() * radius, 7.0, angle.sin() * radius),
            direction: Vec3::new(-angle.cos() * 0.3, -1.0, -angle.sin() * 0.3).normalize(),
            color: Color::rgb(0.6, 0.8, 1.0),
            intensity: 30.0,
            range: 18.0,
            cone: SpotCone::new(0.3, 0.6),
            shadows: i < 2,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 0.05,
        });
    }

    frame
}

fn main() {
    println!("phi_render_wgpu Render Prep & Culling Benchmark");

    // 1. CPU LightList::for_frame (1000 meshes x 32 local lights)
    let large_frame = build_scene(1000, 24, 8);
    measure(
        "LightList::for_frame (1000 meshes x 32 lights)",
        5,
        50,
        || {
            black_box(LightList::for_frame(&large_frame));
        },
    );

    // 2. Headless GPU Standard render (600 meshes, sun + 2 shadowed point + 2 shadowed spot)
    let scene_frame = build_scene(600, 18, 6);
    if let Ok(mut renderer) =
        HeadlessRenderer::new_with_level(640, 360, Some(RenderLevel::Standard))
    {
        measure(
            "Headless Standard 640x360 (600 meshes, shadowed lights)",
            3,
            20,
            || {
                let pixels = renderer.render_to_rgba8(&scene_frame, None).unwrap();
                black_box(pixels.len());
            },
        );
    }

    // 3. Headless GPU Full render (600 meshes, AO prepass + MSAA + shadowed lights)
    if let Ok(mut renderer) = HeadlessRenderer::new_with_level(640, 360, Some(RenderLevel::Full)) {
        measure(
            "Headless Full 640x360 (600 meshes, AO + shadows)",
            3,
            20,
            || {
                let pixels = renderer.render_to_rgba8(&scene_frame, None).unwrap();
                black_box(pixels.len());
            },
        );
    }
}
