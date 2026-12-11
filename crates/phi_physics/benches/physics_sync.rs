//! Benchmark for `phi_physics::PhysicsWorld3D` sync, BVH query preparation, and fixed stepping.
//!
//! Run with: `cargo bench -p phi_physics --bench physics_sync`

use std::hint::black_box;
use std::time::Instant;

use phi_core::{Transform3D, Vec3, World};
use phi_physics::{PhysicsWorld3D, QueryOptions3D, RayQuery3D};
use phi_scene::{Body, BodyKind, Collider3D, ColliderShape3D};

const ROUNDS: usize = 60;

fn measure(label: &str, rounds: usize, mut f: impl FnMut()) {
    for _ in 0..10 {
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

fn build_mixed_world(static_colliders: usize, dynamic_bodies: usize, non_physics: usize) -> World {
    let mut world = World::new();
    // Ground floor
    let ground = world.spawn();
    world.insert_component(ground, Transform3D::from_xyz(0.0, -0.5, 0.0));
    world.insert_component(
        ground,
        Collider3D {
            shape: ColliderShape3D::Box {
                half_extents: Vec3::new(40.0, 0.5, 40.0),
            },
            ..Default::default()
        },
    );
    // Static environment colliders
    for i in 0..static_colliders {
        let e = world.spawn();
        let gx = (i % 25) as f32 * 2.5 - 30.0;
        let gz = (i / 25) as f32 * 2.5 - 25.0;
        world.insert_component(e, Transform3D::from_xyz(gx, 0.5, gz));
        world.insert_component(
            e,
            Collider3D {
                shape: ColliderShape3D::Box {
                    half_extents: Vec3::new(0.5, 0.5, 0.5),
                },
                ..Default::default()
            },
        );
    }
    // Dynamic bodies
    for i in 0..dynamic_bodies {
        let e = world.spawn();
        let gx = (i % 8) as f32 * 2.0 - 7.0;
        let gz = (i / 8) as f32 * 2.0 - 7.0;
        world.insert_component(e, Transform3D::from_xyz(gx, 2.0 + (i % 4) as f32, gz));
        world.insert_component(
            e,
            Body {
                kind: BodyKind::Dynamic,
                ..Default::default()
            },
        );
        world.insert_component(
            e,
            Collider3D {
                shape: ColliderShape3D::Box {
                    half_extents: Vec3::new(0.4, 0.4, 0.4),
                },
                ..Default::default()
            },
        );
    }
    // Non-physics visual/empty entities
    for i in 0..non_physics {
        let e = world.spawn();
        world.insert_component(e, Transform3D::from_xyz(i as f32 * 0.1, 0.0, 0.0));
    }
    world
}

fn cast_16_rays(physics: &mut PhysicsWorld3D) -> usize {
    let mut hits = 0usize;
    for i in 0..16 {
        let angle = (i as f32) * std::f32::consts::TAU / 16.0;
        let query = RayQuery3D {
            from: Vec3::new(angle.cos() * 12.0, 6.0, angle.sin() * 12.0),
            direction: Vec3::NEG_Y,
            max_distance: 20.0,
            options: QueryOptions3D::default(),
        };
        if physics.intersect_ray(&query).unwrap().is_some() {
            hits += 1;
        }
    }
    hits
}

fn main() {
    println!("phi_physics Sync & Query Benchmark ({ROUNDS} rounds)");

    // 1. Static environment + 3x prepare_queries + 16 raycasts (typical frame with Fixed + Update scripts)
    {
        let world = build_mixed_world(500, 0, 500);
        let mut physics = PhysicsWorld3D::default();
        physics.prepare_queries(&world);
        measure(
            "static 500 col + 500 other: 3x prepare_queries + 16 rays",
            ROUNDS,
            || {
                let mut hits = 0;
                for _ in 0..3 {
                    physics.prepare_queries(&world);
                    hits += cast_16_rays(&mut physics);
                }
                black_box(hits);
            },
        );
    }

    // 2. Active scene: 400 static + 64 dynamic + 536 non-physics (full fixed frame)
    {
        let mut world = build_mixed_world(400, 64, 536);
        let mut physics = PhysicsWorld3D::default();
        // Settle bodies slightly before measuring
        for _ in 0..30 {
            physics.prepare_step(&mut world);
            physics.step(&mut world);
        }
        measure(
            "mixed 400 static + 64 dyn + 536 other: full fixed frame",
            ROUNDS,
            || {
                physics.prepare_step(&mut world);
                physics.prepare_queries(&world);
                let h1 = cast_16_rays(&mut physics);
                physics.step(&mut world);
                physics.prepare_queries(&world);
                let h2 = cast_16_rays(&mut physics);
                black_box(h1 + h2);
            },
        );
    }

    // 3. Non-physics scene (e.g. 2D game with 600 entities, 0 3D colliders)
    {
        let mut world = build_mixed_world(0, 0, 600);
        // Remove the ground entity so there are 0 colliders
        let first = world.entities()[0];
        world.despawn(first);
        let mut physics = PhysicsWorld3D::default();
        measure(
            "non-physics 600 entities: 3x prepare_queries + step",
            ROUNDS,
            || {
                physics.prepare_step(&mut world);
                physics.prepare_queries(&world);
                physics.step(&mut world);
                physics.prepare_queries(&world);
                black_box(world.entity_count());
            },
        );
    }
}
