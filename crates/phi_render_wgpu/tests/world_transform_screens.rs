//! Draws the same 2D and 3D scenes with and without a transformed parent.

use std::f32::consts::FRAC_PI_2;

use image::RgbaImage;
use phi_core::{Color, Entity, Quat, Time, Transform2D, Transform3D, Vec2, Vec3, World};
use phi_render::{with_current_frame, FrameDesc, RenderLevel};
use phi_render_cpu::CpuRenderer;
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    set_parent, Body, BodyKind, Camera2D, Camera3D, DirectionalLight, InterpolatedPose3D,
    KeepTransform, Material3D, Mesh3D, MeshShape3D, PostProcessSettings, Shape2D, Sprite2D,
};

const WIDTH: u32 = 480;
const HEIGHT: u32 = 300;

fn sprite(world: &mut World, transform: Transform2D, visual: Sprite2D) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    world.insert_component(entity, visual);
    entity
}

fn mesh(world: &mut World, transform: Transform3D, visual: Mesh3D) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    world.insert_component(entity, visual);
    entity
}

fn scene_2d() -> (FrameDesc, FrameDesc) {
    let mut tree = World::new();
    let mut flat = World::new();
    for world in [&mut tree, &mut flat] {
        world.insert_resource(Camera2D {
            half_height: 5.0,
            clear: phi_scene::CameraClear::Color(Color::rgb(0.035, 0.05, 0.07)),
            ..Default::default()
        });
        world.insert_resource(PostProcessSettings {
            bloom_enabled: false,
            ..Default::default()
        });
    }
    let root = tree.spawn();
    let position = Vec2::new(-0.4, 0.4);
    let scale = Vec2::new(2.0, 1.5);
    tree.insert_component(
        root,
        Transform2D {
            position,
            rotation: FRAC_PI_2,
            scale,
            z: 1.0,
        },
    );

    for (x, y, shape, color) in [
        (-1.3, -0.8, Shape2D::Quad, Color::rgb(0.23, 0.61, 0.66)),
        (1.1, 1.0, Shape2D::Diamond, Color::rgb(0.73, 0.43, 0.25)),
    ] {
        let visual = Sprite2D {
            color,
            shape,
            shape_half_size: 0.82,
            ..Default::default()
        };
        let child = sprite(&mut tree, Transform2D::from_xy(x, y), visual);
        set_parent(&mut tree, child, Some(root), KeepTransform::Local).unwrap();
        sprite(
            &mut flat,
            Transform2D {
                position: position + Vec2::new(-y * scale.y, x * scale.x),
                rotation: FRAC_PI_2,
                scale,
                z: 1.0,
            },
            visual,
        );
    }
    (
        with_current_frame(&mut tree, |frame, _| frame.clone()),
        FrameDesc::extract(&flat),
    )
}

fn material(albedo: Color) -> Material3D {
    Material3D {
        albedo,
        roughness: 0.85,
        ..Default::default()
    }
}

fn scene_3d() -> (FrameDesc, FrameDesc) {
    let mut tree = World::new();
    let mut flat = World::new();
    for world in [&mut tree, &mut flat] {
        world.insert_resource(Camera3D {
            position: Vec3::new(6.0, 4.5, 6.0),
            target: Vec3::new(0.0, 0.45, 0.0),
            ..Default::default()
        });
        world.insert_resource(PostProcessSettings {
            bloom_enabled: false,
            ..Default::default()
        });
        mesh(
            world,
            Transform3D::default().with_scale(Vec3::new(11.0, 1.0, 11.0)),
            Mesh3D::new(MeshShape3D::Plane, material(Color::rgb(0.13, 0.16, 0.20))),
        );
    }
    let root = tree.spawn();
    let turn = Quat::from_rotation_y(FRAC_PI_2);
    let scale = Vec3::new(1.4, 1.1, 1.8);
    tree.insert_component(
        root,
        Transform3D::from_xyz(0.0, 0.6, 0.0)
            .with_rotation(turn)
            .with_scale(scale),
    );
    for (x, shape, color) in [
        (-1.25, MeshShape3D::Sphere, Color::rgb(0.72, 0.45, 0.22)),
        (1.25, MeshShape3D::Cube, Color::rgb(0.22, 0.59, 0.65)),
    ] {
        let visual = Mesh3D::new(shape, material(color));
        let child = mesh(&mut tree, Transform3D::from_xyz(x, 0.0, 0.0), visual);
        set_parent(&mut tree, child, Some(root), KeepTransform::Local).unwrap();
        mesh(
            &mut flat,
            Transform3D::from_xyz(0.0, 0.6, -x * scale.x)
                .with_rotation(turn)
                .with_scale(scale),
            visual,
        );
    }
    (
        with_current_frame(&mut tree, |frame, _| frame.clone()),
        FrameDesc::extract(&flat),
    )
}

fn scene_interpolated_3d() -> (FrameDesc, FrameDesc) {
    let mut tree = World::new();
    let mut flat = World::new();
    for world in [&mut tree, &mut flat] {
        world.insert_resource(Camera3D {
            position: Vec3::new(5.0, 4.0, 7.0),
            target: Vec3::new(0.0, 0.5, 0.0),
            ..Default::default()
        });
        world.insert_resource(PostProcessSettings {
            bloom_enabled: false,
            ..Default::default()
        });
        let floor = Mesh3D::new(MeshShape3D::Plane, material(Color::rgb(0.13, 0.16, 0.20)));
        mesh(
            world,
            Transform3D::default().with_scale(Vec3::new(10.0, 1.0, 10.0)),
            floor,
        );
    }

    let previous = Transform3D::from_xyz(-2.0, 0.8, 0.0);
    let current =
        Transform3D::from_xyz(2.0, 0.8, 0.0).with_rotation(Quat::from_rotation_y(FRAC_PI_2));
    let mut pose = InterpolatedPose3D::new(previous);
    pose.advance(current, true);
    let time = Time::default();
    tree.insert_resource(Time {
        accumulator: time.fixed_dt * 0.5,
        ..time
    });
    let body = tree.spawn();
    tree.insert_component(body, current);
    tree.insert_component(
        body,
        Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        },
    );
    tree.insert_component(body, pose);
    let blended_center = Vec3::new(0.0, 0.8, 0.0);
    let blended_rotation = Quat::from_rotation_y(FRAC_PI_2 * 0.5);
    for (x, shape, color) in [
        (-1.3, MeshShape3D::Sphere, Color::rgb(0.72, 0.45, 0.22)),
        (1.3, MeshShape3D::Cube, Color::rgb(0.22, 0.59, 0.65)),
    ] {
        let visual = Mesh3D::new(shape, material(color));
        let child = mesh(&mut tree, Transform3D::from_xyz(x, 0.0, 0.0), visual);
        set_parent(&mut tree, child, Some(body), KeepTransform::Local).unwrap();
        mesh(
            &mut flat,
            Transform3D {
                position: blended_center + blended_rotation * Vec3::new(x, 0.0, 0.0),
                rotation: blended_rotation,
                ..Default::default()
            },
            visual,
        );
    }
    (
        with_current_frame(&mut tree, |frame, _| frame.clone()),
        FrameDesc::extract(&flat),
    )
}

#[test]
fn trees_match_their_flat_references_on_all_render_levels() {
    let scenes = [
        ("2d", scene_2d()),
        ("3d", scene_3d()),
        ("interpolated-3d", scene_interpolated_3d()),
    ];
    for level in [RenderLevel::Full, RenderLevel::Standard, RenderLevel::Basic] {
        if level == RenderLevel::Basic {
            let mut renderer = CpuRenderer::new(WIDTH, HEIGHT).unwrap();
            compare(level, &scenes, |frame| {
                renderer.render(frame, None).unwrap();
                renderer.rgba().to_vec()
            });
        } else {
            let mut renderer =
                HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
            assert_eq!(renderer.caps().level, level);
            compare(level, &scenes, |frame| {
                renderer.render_to_rgba8(frame, None).unwrap()
            });
        }
    }
}

#[test]
fn a_sheared_mesh_uses_its_surface_normal_on_gpu_levels() {
    let mut world = World::new();
    let parent = world.spawn();
    let scale = Vec3::new(4.0, 0.7, 3.0);
    let turn = Quat::from_rotation_z(0.67);
    world.insert_component(parent, Transform3D::default().with_scale(scale));
    let child = mesh(
        &mut world,
        Transform3D::default().with_rotation(turn),
        Mesh3D::new(MeshShape3D::Plane, material(Color::rgb(0.5, 0.5, 0.5))),
    );
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();

    let tangent_x = scale * (turn * Vec3::X);
    let tangent_z = scale * (turn * Vec3::Z);
    let normal = tangent_z.cross(tangent_x).normalize();
    world.insert_resource(Camera3D {
        position: normal * 4.0 + Vec3::Z,
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        direction: -normal,
        intensity: 3.0,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let tree = with_current_frame(&mut world, |frame, _| frame.clone());
    let mut reference = tree.clone();
    // A plane's vertices all have y = 0. Replacing its Y column keeps the geometry fixed.
    reference.meshes[0].transform.y_axis = normal.extend(0.0);

    let scenes = [("sheared-plane", (tree, reference))];
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        compare(level, &scenes, |frame| {
            renderer.render_to_rgba8(frame, None).unwrap()
        });
    }
}

#[test]
fn a_lit_plane_keeps_its_normal_with_large_and_small_world_scales() {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.25, 0.0),
        target: Vec3::ZERO,
        up: Vec3::Z,
        near: 0.01,
        far: 0.8,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        direction: Vec3::NEG_Y,
        intensity: 3.0,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    mesh(
        &mut world,
        Transform3D::default().with_scale(Vec3::new(1.4, 1.0, 1.4)),
        Mesh3D::new(MeshShape3D::Plane, material(Color::rgb(0.5, 0.5, 0.5))),
    );
    let reference = FrameDesc::extract(&world);
    let level = RenderLevel::Standard;
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
    assert_eq!(renderer.caps().level, level);
    for (name, span, height) in [
        ("large-uniform-plane", 1e10, 1e10),
        ("small-uniform-plane", 1e-12, 1e-12),
        ("wide-plane", 2.0_f32.powi(64), 1.0),
        ("tall-plane-axis", 1.0, 1e12),
    ] {
        let mut scaled = reference.clone();
        scaled.meshes[0].transform.x_axis *= span;
        scaled.meshes[0].transform.y_axis *= height;
        scaled.meshes[0].transform.z_axis *= span;
        scaled.camera_3d.position *= span;
        scaled.camera_3d.near *= span;
        scaled.camera_3d.far *= span;
        // Scaling the camera and the plane by the same span keeps its projection fixed.
        let scenes = [(name, (scaled, reference.clone()))];
        compare(level, &scenes, |frame| {
            renderer.render_to_rgba8(frame, None).unwrap()
        });
    }
}

fn compare(
    level: RenderLevel,
    scenes: &[(&str, (FrameDesc, FrameDesc))],
    mut capture: impl FnMut(&FrameDesc) -> Vec<u8>,
) {
    for (name, (tree, flat)) in scenes {
        let actual = RgbaImage::from_raw(WIDTH, HEIGHT, capture(tree)).unwrap();
        let reference = RgbaImage::from_raw(WIDTH, HEIGHT, capture(flat)).unwrap();
        if let Some(folder) = std::env::var_os("PHI_TREE_SCREENSHOT_DIR") {
            let folder = std::path::PathBuf::from(folder);
            std::fs::create_dir_all(&folder).unwrap();
            let backend = format!("{level:?}").to_ascii_lowercase();
            actual
                .save(folder.join(format!("{name}-{backend}.png")))
                .unwrap();
        }
        // A fractional pixel at an edge can round differently when the transforms are composed.
        let changed = actual
            .pixels()
            .zip(reference.pixels())
            .filter(|(actual, reference)| {
                actual
                    .0
                    .iter()
                    .zip(reference.0)
                    .any(|(&a, b)| a.abs_diff(b) > 8)
            })
            .count();
        assert!(
            changed <= (WIDTH * HEIGHT / 500) as usize,
            "{level:?} {name}: {changed} pixels differ from the flat reference"
        );
    }
}
