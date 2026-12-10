use std::hint::black_box;
use std::time::{Duration, Instant};

use phi_core::{Color, Mat4, Quat, Transform2D, Vec2, Vec3, World};
use phi_render::{
    FrameDesc, MeshInstanceDesc, PointLightDesc, SpotCone, SpotLightDesc, SpriteDesc,
};
use phi_render_cpu::CpuRenderer;
use phi_scene::{
    Camera2D, Camera3D, DirectionalLight, Environment, Material3D, MeshShape3D, MeshSource3D,
    PostProcessSettings, Shape2D,
};

fn build_2d_scene() -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        position: Vec2::ZERO,
        half_height: 12.0,
        clear_color: Color::rgb(0.02, 0.02, 0.05),
    });
    world.insert_resource(PostProcessSettings::default());
    let mut frame = FrameDesc::extract(&world);

    let shapes = [
        Shape2D::Circle,
        Shape2D::Quad,
        Shape2D::Diamond,
        Shape2D::Triangle,
        Shape2D::Ring,
    ];
    let colors = [
        Color::NEON_CYAN,
        Color::NEON_MAGENTA,
        Color::rgb(1.0, 0.8, 0.2),
        Color::rgb(0.3, 1.0, 0.4),
    ];

    for i in 0..200 {
        let col = (i % 20) as f32 - 9.5;
        let row = (i / 20) as f32 - 4.5;
        frame.sprites.push(SpriteDesc {
            transform: Transform2D {
                position: Vec2::new(col * 1.9, row * 2.1),
                rotation: (i as f32) * 0.27,
                scale: Vec2::splat(0.75 + (i % 3) as f32 * 0.3),
                z: (i % 5) as f32 * 0.1,
            },
            color: colors[i % colors.len()],
            emissive: if i % 2 == 0 { 2.4 } else { 0.7 },
            shape: shapes[i % shapes.len()],
            image: None,
            region: None,
            filter: phi_scene::ImageFilter::Smooth,
        });
    }
    frame
}

fn build_3d_scene(mesh_count: usize, local_light_count: usize, fog_density: f32) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 6.0, 14.0),
        target: Vec3::new(0.0, 1.0, 0.0),
        up: Vec3::Y,
        fov_y_degrees: 55.0,
        near: 0.1,
        far: 120.0,
    });
    world.insert_resource(DirectionalLight {
        direction: Vec3::new(-0.4, -0.8, -0.3).normalize(),
        color: Color::rgb(1.0, 0.96, 0.88),
        intensity: 2.2,
        ..Default::default()
    });
    world.insert_resource(Environment {
        fog_density,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings::default());
    let mut frame = FrameDesc::extract(&world);

    // Ground plane
    frame.meshes.push(MeshInstanceDesc {
        mesh: MeshSource3D::Shape(MeshShape3D::Plane),
        transform: Mat4::from_scale(Vec3::splat(40.0)),
        material: Material3D {
            albedo: Color::rgb(0.28, 0.30, 0.34),
            roughness: 0.85,
            ..Default::default()
        },
        not_shadow_caster: false,
        not_shadow_receiver: false,
    });

    let shapes = [
        MeshShape3D::Cube,
        MeshShape3D::Sphere,
        MeshShape3D::Cylinder,
        MeshShape3D::Pyramid,
    ];
    let grid = (mesh_count as f32).sqrt().ceil() as usize;
    for i in 0..mesh_count {
        let gx = (i % grid) as f32 - grid as f32 * 0.5;
        let gz = (i / grid) as f32 - grid as f32 * 0.5;
        let pos = Vec3::new(gx * 3.0, 0.75, gz * 3.0);
        frame.meshes.push(MeshInstanceDesc {
            mesh: MeshSource3D::Shape(shapes[i % shapes.len()]),
            transform: Mat4::from_scale_rotation_translation(
                Vec3::splat(0.9),
                Quat::from_rotation_y((i as f32) * 0.31),
                pos,
            ),
            material: Material3D {
                albedo: Color::rgb(0.75, 0.55, 0.45),
                emissive: if i % 11 == 0 {
                    Color::NEON_CYAN
                } else {
                    Color::BLACK
                },
                emissive_strength: if i % 11 == 0 { 2.5 } else { 0.0 },
                ..Default::default()
            },
            not_shadow_caster: false,
            not_shadow_receiver: false,
        });
    }

    for i in 0..local_light_count {
        let angle = (i as f32 / local_light_count.max(1) as f32) * std::f32::consts::TAU;
        let radius = 4.0 + (i % 4) as f32 * 5.0;
        let pos = Vec3::new(angle.cos() * radius, 2.2, angle.sin() * radius);
        if i % 4 == 3 {
            frame.spot_lights.push(SpotLightDesc {
                position: pos,
                direction: Vec3::new(0.0, -1.0, -0.25).normalize(),
                color: Color::rgb(1.0, 0.85, 0.6),
                intensity: 10.0,
                range: 10.0,
                cone: SpotCone::new(0.3, 0.6),
                shadows: false,
                shadow_depth_bias: 0.02,
                shadow_normal_bias: 1.0,
            });
        } else {
            frame.point_lights.push(PointLightDesc {
                position: pos,
                color: Color::rgb(1.0, 0.75, 0.45),
                intensity: 8.0,
                radius: 7.0,
                shadows: false,
                shadow_depth_bias: 0.08,
                shadow_normal_bias: 0.6,
            });
        }
    }

    frame
}

fn bench(name: &str, warmup: usize, iters: usize, mut f: impl FnMut()) {
    for _ in 0..warmup {
        f();
    }
    let mut times = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t0 = Instant::now();
        f();
        times.push(t0.elapsed());
    }
    times.sort();
    let median = times[iters / 2];
    let p90 = times[(iters * 9) / 10];
    println!(
        "  {name:<54} median {:8.1} us | p90 {:8.1} us",
        to_us(median),
        to_us(p90)
    );
}

fn to_us(d: Duration) -> f64 {
    d.as_secs_f64() * 1_000_000.0
}

fn main() {
    println!("phi_render_cpu Software Renderer Benchmark");

    let mut renderer = CpuRenderer::new(640, 360).expect("cpu renderer");

    let scene_2d = build_2d_scene();
    bench("2D 640x360 (200 sprites + bloom + tonemap)", 3, 25, || {
        renderer.render(black_box(&scene_2d), None).unwrap();
        black_box(renderer.rgba()[0]);
    });

    let scene_3d_lit = build_3d_scene(120, 10, 0.02);
    bench(
        "3D 640x360 (120 meshes, 10 lights, fog + bloom)",
        3,
        25,
        || {
            renderer.render(black_box(&scene_3d_lit), None).unwrap();
            black_box(renderer.rgba()[0]);
        },
    );

    let scene_3d_scaled = build_3d_scene(500, 16, 0.0);
    bench(
        "3D 640x360 (500 meshes, 16 lights, no fog + bloom)",
        3,
        25,
        || {
            renderer.render(black_box(&scene_3d_scaled), None).unwrap();
            black_box(renderer.rgba()[0]);
        },
    );
}
