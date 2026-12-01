//! Example #2: Neon Citadel 3D — Stylized PBR + Dynamic Point Lights + Shared HDR Bloom.

use std::f32::consts::TAU;

use phi_engine::prelude::*;

/// Marker component for orbiting luminous crystal satellites.
struct Orbiter {
    radius: f32,
    height: f32,
    speed: f32,
    phase: f32,
}

/// Marker component for the central levitating crystal spire.
struct CentralSpire;

fn spawn_mesh(
    world: &mut World,
    name: &str,
    transform: Transform3D,
    shape: MeshShape3D,
    material: Material3D,
) -> Entity {
    let e = world.spawn();
    world.insert_component(e, Name(name.to_string()));
    world.insert_component(e, transform);
    world.insert_component(e, Mesh3D::new(shape, material));
    e
}

fn setup_citadel(world: &mut World) {
    world.insert_resource(PostProcessSettings {
        bloom_enabled: true,
        bloom_threshold: 0.90,
        bloom_intensity: 0.58,
        bloom_knee: 0.35,
        exposure: 1.15,
        saturation: 1.30,
        vibrance: 0.24,
        contrast: 1.08,
    });

    world.insert_resource(DirectionalLight {
        direction: Vec3::new(-0.5, -0.75, -0.45),
        color: Color::rgb(1.0, 0.88, 0.72),
        intensity: 2.6,
        sky_ambient: Color::rgb(0.18, 0.28, 0.55),
        ground_ambient: Color::rgb(0.10, 0.05, 0.16),
    });

    // Metallic dark architectural plaza with glowing world-space floor grid
    spawn_mesh(
        world,
        "citadel_floor",
        Transform3D::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(42.0, 1.0, 42.0)),
        MeshShape3D::Plane,
        Material3D::pbr(Color::rgb(0.10, 0.13, 0.20), 0.75, 0.26),
    );

    // Stepped metallic dais under the central crystal
    spawn_mesh(
        world,
        "dais_base",
        Transform3D::from_xyz(0.0, 0.25, 0.0).with_scale(Vec3::new(6.5, 0.5, 6.5)),
        MeshShape3D::Cylinder,
        Material3D::pbr(Color::rgb(0.16, 0.20, 0.30), 0.82, 0.22),
    );
    spawn_mesh(
        world,
        "dais_trim",
        Transform3D::from_xyz(0.0, 0.52, 0.0).with_scale(Vec3::new(5.2, 0.08, 5.2)),
        MeshShape3D::Cylinder,
        Material3D::emissive(Color::NEON_CYAN, 1.5),
    );

    // Central levitating crystal spire
    let spire = spawn_mesh(
        world,
        "central_crystal",
        Transform3D::from_xyz(0.0, 3.1, 0.0).with_scale(Vec3::new(1.8, 2.6, 1.8)),
        MeshShape3D::Pyramid,
        Material3D::emissive(Color::NEON_CYAN, 2.0),
    );
    world.insert_component(spire, CentralSpire);
    world.insert_component(spire, PointLight::new(Color::NEON_CYAN, 11.0, 18.0));

    // Ring of 8 tall brushed-metal monolith pillars with glowing neon beacons on top
    for i in 0..8 {
        let a = (i as f32 / 8.0) * TAU;
        let dist = 7.4;
        let px = a.cos() * dist;
        let pz = a.sin() * dist;
        let height = if i % 2 == 0 { 5.4 } else { 3.8 };

        spawn_mesh(
            world,
            &format!("pillar_{i}"),
            Transform3D::from_xyz(px, height * 0.5, pz)
                .with_rotation(Quat::from_rotation_y(-a))
                .with_scale(Vec3::new(1.1, height, 1.1)),
            MeshShape3D::Cube,
            Material3D::pbr(Color::SLATE_METAL, 0.78, 0.24),
        );

        let accent = if i % 2 == 0 {
            Color::NEON_MAGENTA
        } else {
            Color::NEON_GOLD
        };
        spawn_mesh(
            world,
            &format!("pillar_cap_{i}"),
            Transform3D::from_xyz(px, height + 0.28, pz).with_scale(Vec3::new(0.75, 0.35, 0.75)),
            MeshShape3D::Cube,
            Material3D::emissive(accent, 3.4),
        );
    }

    // Three orbiting luminous PBR spheres casting live colored point lights across the pillars
    let orbiters = [
        ("orb_magenta", Color::NEON_MAGENTA, 4.4, 2.6, 0.85, 0.0),
        ("orb_gold", Color::NEON_GOLD, 5.2, 3.8, -0.65, 2.1),
        ("orb_lime", Color::NEON_LIME, 3.6, 1.8, 1.15, 4.2),
    ];
    for (name, color, radius, height, speed, phase) in orbiters {
        let e = spawn_mesh(
            world,
            name,
            Transform3D::from_xyz(radius, height, 0.0).with_uniform_scale(0.85),
            MeshShape3D::Sphere,
            Material3D::emissive(color, 3.8),
        );
        world.insert_component(e, PointLight::new(color, 16.0, 16.0));
        world.insert_component(
            e,
            Orbiter {
                radius,
                height,
                speed,
                phase,
            },
        );
    }
}

fn animate_citadel(world: &mut World) {
    let t = world
        .get_resource::<Time>()
        .map(|tm| tm.elapsed as f32)
        .unwrap_or(0.0);

    // Gentle levitation & rotation of central crystal
    let spires: Vec<Entity> = world
        .query::<CentralSpire>()
        .into_iter()
        .map(|(e, _)| e)
        .collect();
    for e in spires {
        if let Some(tr) = world.get_component_mut::<Transform3D>(e) {
            tr.position.y = 3.0 + (t * 1.8).sin() * 0.35;
            tr.rotation = Quat::from_rotation_y(t * 0.75);
        }
    }

    // Orbit luminous point-light spheres
    let orbiters: Vec<(Entity, f32, f32, f32, f32)> = world
        .query::<Orbiter>()
        .into_iter()
        .map(|(e, o)| (e, o.radius, o.height, o.speed, o.phase))
        .collect();
    for (e, radius, height, speed, phase) in orbiters {
        let a = t * speed + phase;
        if let Some(tr) = world.get_component_mut::<Transform3D>(e) {
            tr.position = Vec3::new(
                a.cos() * radius,
                height + (t * 2.2 + phase).sin() * 0.45,
                a.sin() * radius,
            );
        }
    }

    // Smooth cinematic camera orbit framing cleanly between front pillars
    let input = world
        .get_resource::<InputState>()
        .map(|i| i.actions)
        .unwrap_or_default();
    let cam_angle = 0.14 + t * 0.24 + input.move_x * 0.6;
    let cam_dist = (15.4 - input.move_y * 3.0).clamp(7.0, 22.0);
    if let Some(cam) = world.get_resource_mut::<Camera3D>() {
        cam.position = Vec3::new(cam_angle.cos() * cam_dist, 7.6, cam_angle.sin() * cam_dist);
        cam.target = Vec3::new(0.0, 2.1, 0.0);
    }
}

fn build_app(_headless: bool) -> App {
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(InputPlugin)
        .add_system(Stage::Startup, setup_citadel)
        .add_system(Stage::Update, animate_citadel);
    app
}

fn main() {
    let config = GameConfig {
        title: "Phi Engine — Neon Citadel 3D (PBR + HDR Bloom)".to_string(),
        ..Default::default()
    };
    run_game(config, build_app, |_app, _frame| {});
}
