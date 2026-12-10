//! Microbenchmarks for `phi_core::World` and `App` ECS hot paths.
//!
//! Run with: `cargo bench -p phi_core --bench ecs_bench`

use std::hint::black_box;
use std::time::{Duration, Instant};

use phi_core::{App, Entity, Name, Stage, Tag, Transform2D, Transform3D, Vec3, World};

const ENTITY_COUNT: usize = 2_000;
const ROUNDS: usize = 50;

#[derive(Clone, Copy)]
struct Velocity(Vec3);

#[derive(Clone, Copy)]
struct Health(f32);

fn measure(label: &str, rounds: usize, mut f: impl FnMut()) -> Duration {
    for _ in 0..5 {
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
        "  {label:<44} median {:>8.2} us | p90 {:>8.2} us",
        median.as_secs_f64() * 1e6,
        p90.as_secs_f64() * 1e6
    );
    median
}

fn build_world(n: usize) -> (World, Vec<Entity>) {
    let mut world = World::new();
    let mut entities = Vec::with_capacity(n);
    for i in 0..n {
        let e = world.spawn();
        world.insert_component(
            e,
            Transform3D::from_xyz(i as f32 * 0.1, (i % 10) as f32, -(i as f32 * 0.05)),
        );
        world.insert_component(e, Velocity(Vec3::new(0.5, -0.25, 1.0)));
        if i % 2 == 0 {
            world.insert_component(e, Health(100.0));
        }
        if i % 4 == 0 {
            world.insert_component(e, Transform2D::default());
        }
        if i % 5 == 0 {
            world.insert_component(e, Name(format!("ent_{i}")));
            world.insert_component(e, Tag("active".to_owned()));
        }
        entities.push(e);
    }
    (world, entities)
}

fn main() {
    println!("phi_core ECS Benchmark ({ENTITY_COUNT} entities, {ROUNDS} rounds)");

    let (mut world, entities) = build_world(ENTITY_COUNT);

    // 1. Random-order component lookup (get_component)
    let lookup_order: Vec<Entity> = (0..ENTITY_COUNT)
        .map(|i| entities[(i * 7919) % ENTITY_COUNT])
        .collect();
    measure("get_component x2000 (shuffled)", ROUNDS, || {
        let mut acc = 0.0f32;
        for &e in &lookup_order {
            if let Some(t) = world.get_component::<Transform3D>(e) {
                acc += t.position.x;
            }
            if let Some(v) = world.get_component::<Velocity>(e) {
                acc += v.0.x;
            }
        }
        black_box(acc);
    });

    // 2. Mutable update loop via get_component_mut
    measure("get_component_mut x2000 (pos += vel)", ROUNDS, || {
        for &e in &entities {
            let v = world.get_component::<Velocity>(e).copied().unwrap();
            if let Some(t) = world.get_component_mut::<Transform3D>(e) {
                t.position += v.0 * 0.016;
            }
        }
        black_box(world.entity_count());
    });

    // 3. query::<T>() (allocating Vec API — baseline)
    measure("query::<Transform3D>() x10", ROUNDS, || {
        let mut acc = 0.0f32;
        for _ in 0..10 {
            for (_, t) in world.query::<Transform3D>() {
                acc += t.position.x + t.position.y;
            }
        }
        black_box(acc);
    });

    // 3b. Zero-alloc iter_component::<T>() x10
    measure("iter_component::<Transform3D>() x10", ROUNDS, || {
        let mut acc = 0.0f32;
        for _ in 0..10 {
            for (_, t) in world.iter_component::<Transform3D>() {
                acc += t.position.x + t.position.y;
            }
        }
        black_box(acc);
    });

    // 4. entities() x10
    measure("world.entities() x10", ROUNDS, || {
        let mut count = 0usize;
        for _ in 0..10 {
            count += world.entities().len();
        }
        black_box(count);
    });

    // 4b. Zero-alloc iter_entities() x10
    measure("world.iter_entities() x10", ROUNDS, || {
        let mut count = 0usize;
        for _ in 0..10 {
            count += world.iter_entities().count();
        }
        black_box(count);
    });

    // 5. Spawn + insert 4 components + despawn churn (1000 entities)
    measure("spawn + 4 inserts + despawn x1000", 20, || {
        let mut w = World::new();
        let mut ids = Vec::with_capacity(1000);
        for i in 0..1000 {
            let e = w.spawn();
            w.insert_component(e, Transform3D::from_xyz(i as f32, 0.0, 0.0));
            w.insert_component(e, Velocity(Vec3::X));
            w.insert_component(e, Health(100.0));
            w.insert_component(e, Transform2D::default());
            ids.push(e);
        }
        for e in ids {
            w.despawn(e);
        }
        black_box(w.entity_count());
    });

    // 6. Full App::tick with realistic multi-stage systems
    let mut app = App::new();
    let (w, _) = build_world(ENTITY_COUNT);
    app.world = w;
    app.add_system(Stage::FixedUpdate, |world| {
        let ents = world.entities();
        for e in ents {
            if let Some(v) = world.get_component::<Velocity>(e).copied() {
                if let Some(t) = world.get_component_mut::<Transform3D>(e) {
                    t.position += v.0 * 0.016;
                }
            }
        }
    });
    app.add_system(Stage::Update, |world| {
        let mut sum = 0.0f32;
        for (e, h) in world.query::<Health>() {
            if let Some(t) = world.get_component::<Transform3D>(e) {
                sum += h.0 + t.position.x;
            }
        }
        black_box(sum);
    });
    app.add_system(Stage::PostUpdate, |world| {
        let mut sum = 0.0f32;
        for (_, t) in world.query::<Transform3D>() {
            sum += t.position.z;
        }
        black_box(sum);
    });
    measure("App::tick (3 stages, 2000 entities)", ROUNDS, || {
        app.tick(1.0 / 60.0);
    });
}
