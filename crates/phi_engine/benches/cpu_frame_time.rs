//! End-to-end CPU frame time benchmark across real example games and a scaled 1,000-entity
//! 3D + physics + lights + scripting stress scene, with per-stage timing breakdown.
//!
//! Run with: `cargo bench --offline -p phi_engine --bench cpu_frame_time`

use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use phi_engine::core::{App, Color, Entity, Name, StageTimings, Tag, Time, Transform3D, Vec3};
use phi_engine::input::{GamepadBackend, InputMap, InputPlugin};
use phi_engine::physics::Physics3DPlugin;
use phi_engine::render::{FrameDesc, LightList, RenderPlugin};
use phi_engine::scene::{
    set_parent, Body, BodyKind, Collider3D, ColliderShape3D, KeepTransform, Material3D, Mesh3D,
    MeshShape3D, PointLight, ScenePlugin, ScriptAttachment, ScriptComponents, SpotLight,
};
use phi_engine::script::{ScriptPlugin, ScriptRuntime, ScriptSource, ScriptStepProfile};
use phi_engine::ui::UiPlugin;
use phi_engine::{LoadedProject, ReplayInput};

const WARM_UP: usize = 120;
const MEASURE_FRAMES: usize = 240;

#[derive(Default, Clone, Copy)]
struct AggregateStages {
    pre_update: Duration,
    fixed_update: Duration,
    fixed_post_update: Duration,
    update: Duration,
    post_update: Duration,
    render: Duration,
    clear_events: Duration,
    light_list: Duration,
    total: Duration,
}

impl AggregateStages {
    fn add(&mut self, s: StageTimings, light_list: Duration) {
        self.pre_update += s.pre_update;
        self.fixed_update += s.fixed_update;
        self.fixed_post_update += s.fixed_post_update;
        self.update += s.update;
        self.post_update += s.post_update;
        self.render += s.render;
        self.clear_events += s.clear_events;
        self.light_list += light_list;
        self.total += s.total + light_list;
    }
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root")
}

fn load_example(rel: &str, entry_scene: Option<&str>) -> App {
    let dir = repo_root().join(rel);
    let mut project = LoadedProject::load(&dir).expect("example project loads");
    if let Some(scene) = entry_scene {
        project.manifest.project.entry_scene = scene.to_owned();
    }
    let mut app = project.build_app(true).expect("example builds");
    app.world.remove_resource::<GamepadBackend>();
    app.startup();
    app
}

fn check_no_script_error(app: &App) {
    if let Some(rt) = app.world.get_resource::<ScriptRuntime>() {
        assert!(
            rt.last_error().is_none(),
            "script error: {:?}",
            rt.last_error()
        );
    }
}

fn step_with_input(app: &mut App, controls: &ReplayInput) -> (StageTimings, Duration) {
    // Prepare input exactly like ReplayInput::try_step_fixed, then run tick_profiled.
    let input = app
        .world
        .get_resource_mut::<phi_engine::input::InputState>()
        .expect("InputState");
    input.clear_synthetic();
    for (name, &value) in &controls.axes {
        input.set_synthetic_axis(name.as_str(), value);
    }
    for (name, &pressed) in &controls.actions {
        input.set_synthetic_action(name.as_str(), pressed);
    }
    let fixed_dt = app.world.resource_or_default::<Time>().fixed_dt;
    let timings = app.tick_profiled(fixed_dt);
    let t = Instant::now();
    if let Some(frame) = app.world.get_resource::<FrameDesc>() {
        black_box(LightList::for_frame(frame));
    }
    let light_list = t.elapsed();
    (timings, light_list)
}

fn run_bench(
    label: &str,
    app: &mut App,
    warmup: usize,
    frames: usize,
    mut make_input: impl FnMut(&App, usize) -> ReplayInput,
) {
    for i in 0..warmup {
        let input = make_input(app, i);
        let _ = step_with_input(app, &input);
        check_no_script_error(app);
    }

    let profile_script = std::env::var_os("PHI_PROFILE").is_some();
    if profile_script {
        app.world.insert_resource(ScriptStepProfile::default());
    }
    let mut samples = Vec::with_capacity(frames);
    let mut agg = AggregateStages::default();
    for i in 0..frames {
        let input = make_input(app, warmup + i);
        let (timings, light_list) = step_with_input(app, &input);
        check_no_script_error(app);
        samples.push(timings.total + light_list);
        agg.add(timings, light_list);
    }
    let script_prof = if profile_script {
        app.world
            .remove_resource::<ScriptStepProfile>()
            .unwrap_or_default()
    } else {
        ScriptStepProfile::default()
    };

    samples.sort_unstable();
    let median = percentile(&samples, 0.5);
    let p90 = percentile(&samples, 0.9);
    let p99 = percentile(&samples, 0.99);
    let n = frames as f64;
    let mean_us = agg.total.as_secs_f64() * 1e6 / n;
    let entity_count = app.world.entity_count();

    println!("\n=== {label} ({entity_count} entities, {frames} frames) ===");
    println!(
        "  total:  median {:>7.1} us | mean {:>7.1} us | p90 {:>7.1} us | p99 {:>7.1} us ({:.0} FPS equiv)",
        median.as_secs_f64() * 1e6,
        mean_us,
        p90.as_secs_f64() * 1e6,
        p99.as_secs_f64() * 1e6,
        1e6 / (median.as_secs_f64() * 1e6).max(0.001)
    );
    println!(
        "  stages (mean us/frame): Pre {:>5.1} | Fixed {:>7.1} | FixedPost {:>6.1} | Update {:>7.1} | Post {:>6.1} | LightList {:>5.1}",
        agg.pre_update.as_secs_f64() * 1e6 / n,
        agg.fixed_update.as_secs_f64() * 1e6 / n,
        agg.fixed_post_update.as_secs_f64() * 1e6 / n,
        agg.update.as_secs_f64() * 1e6 / n,
        agg.post_update.as_secs_f64() * 1e6 / n,
        agg.light_list.as_secs_f64() * 1e6 / n,
    );
    if script_prof.calls > 0 {
        println!(
            "  script ({:.1} calls/f, mean us/frame): prop {:>5.1} | phys_sync {:>6.1} | prep {:>5.1} | encode {:>5.1} | JS {:>7.1} | decode {:>6.1} | apply {:>5.1}",
            script_prof.calls as f64 / n,
            script_prof.propagate_ns as f64 / 1e3 / n,
            script_prof.physics_sync_ns as f64 / 1e3 / n,
            script_prof.payload_prep_ns as f64 / 1e3 / n,
            script_prof.encode_ns as f64 / 1e3 / n,
            script_prof.js_exec_ns as f64 / 1e3 / n,
            script_prof.decode_ns as f64 / 1e3 / n,
            script_prof.apply_ns as f64 / 1e3 / n,
        );
        println!(
            "  JS breakdown (mean us/frame): parse {:>6.1} | sync {:>6.1} | active {:>6.1} | hooks {:>7.1} | flush {:>7.1} | stringify {:>6.1}",
            script_prof.js_parse_us / n,
            script_prof.js_sync_us / n,
            script_prof.js_active_us / n,
            script_prof.js_hooks_us / n,
            script_prof.js_flush_us / n,
            script_prof.js_stringify_us / n,
        );
    }
}

fn percentile(sorted: &[Duration], fraction: f64) -> Duration {
    let index = ((sorted.len() - 1) as f64 * fraction).round() as usize;
    sorted[index]
}

fn build_stress_1000_3d() -> (App, PathBuf) {
    let script_dir = repo_root().join("target/bench_stress_scripts");
    std::fs::create_dir_all(&script_dir).expect("create bench script dir");
    let script_path = script_dir.join("index.ts");
    let script_src = r#"
import { Component, registerComponents, Transform3D } from 'phi-engine/scene';
import { Physics } from 'phi-engine/physics';
import { Vector3 } from 'phi-engine/math';

class Orbiter extends Component {
  speed = 1.5;
  radius = 3.0;
  phase = 0.0;
  angle = 0.0;
  raycast = false;

  onFixedUpdate(dt: number): void {
    this.angle += this.speed * dt;
    const a = this.angle + this.phase;
    this.entity.transform3d.x = Math.cos(a) * this.radius;
    this.entity.transform3d.z = Math.sin(a) * this.radius;
    if (this.raycast) {
      Physics.intersectRay(
        new Vector3(this.entity.transform3d.x, 5.0, this.entity.transform3d.z),
        new Vector3(0, -1, 0),
        20.0,
      );
    }
  }

  onUpdate(dt: number): void {
    this.entity.transform3d.y = 1.0 + Math.sin(this.angle * 2.0 + dt) * 0.25;
  }
}

class Coordinator extends Component {
  tickCount = 0;

  onUpdate(_dt: number): void {
    this.tickCount += 1;
    if ((this.tickCount & 3) === 0) {
      const movers = this.scene.findByTag('mover');
      if (movers.length === 0) throw new Error('expected movers');
    }
  }
}

registerComponents({ Orbiter, Coordinator });
"#;
    std::fs::write(&script_path, script_src).expect("write stress script");

    let mut app = App::new();
    app.add_plugin(InputPlugin::with_map(InputMap::default()))
        .add_plugin(ScenePlugin)
        .add_plugin(Physics3DPlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            script_path.clone(),
        )))
        .add_plugin(UiPlugin)
        .add_plugin(RenderPlugin);
    app.world.remove_resource::<GamepadBackend>();

    // Ground floor static collider
    let ground = app.world.spawn();
    app.world
        .insert_component(ground, Name("Ground".to_owned()));
    app.world.insert_component(
        ground,
        Transform3D::from_xyz(0.0, -0.5, 0.0).with_scale(Vec3::new(60.0, 1.0, 60.0)),
    );
    app.world.insert_component(
        ground,
        Mesh3D::new(MeshShape3D::Cube, Material3D::default()),
    );
    app.world.insert_component(
        ground,
        Body {
            kind: BodyKind::Static,
            ..Default::default()
        },
    );
    app.world.insert_component(
        ground,
        Collider3D {
            shape: ColliderShape3D::Box {
                half_extents: Vec3::new(30.0, 0.5, 30.0),
            },
            ..Default::default()
        },
    );

    // 1 Coordinator entity
    let coord = app.world.spawn();
    app.world
        .insert_component(coord, Name("Coordinator".to_owned()));
    app.world.insert_component(
        coord,
        ScriptComponents(vec![ScriptAttachment {
            component: "Coordinator".to_owned(),
            props: Default::default(),
        }]),
    );

    // 660 static environment meshes (180 with static box colliders, 100 as parent-child pairs)
    let mut static_parents: Vec<Entity> = Vec::with_capacity(100);
    for i in 0..660 {
        let e = app.world.spawn();
        let gx = (i % 30) as f32 * 2.0 - 30.0;
        let gz = (i / 30) as f32 * 2.0 - 22.0;
        app.world
            .insert_component(e, Transform3D::from_xyz(gx, 0.5, gz));
        app.world.insert_component(
            e,
            Mesh3D::new(
                if i % 2 == 0 {
                    MeshShape3D::Cube
                } else {
                    MeshShape3D::Sphere
                },
                Material3D::default(),
            ),
        );
        if i < 180 {
            app.world.insert_component(
                e,
                Body {
                    kind: BodyKind::Static,
                    ..Default::default()
                },
            );
            app.world.insert_component(
                e,
                Collider3D {
                    shape: ColliderShape3D::Box {
                        half_extents: Vec3::splat(0.5),
                    },
                    ..Default::default()
                },
            );
        }
        if i < 100 {
            static_parents.push(e);
        } else if i < 200 {
            let parent = static_parents[i - 100];
            app.world
                .insert_component(e, Transform3D::from_xyz(0.0, 1.0, 0.0));
            set_parent(&mut app.world, e, Some(parent), KeepTransform::Local).unwrap();
        }
    }

    // 200 scripted moving entities (first 100 have child meshes attached; first 16 do raycasts)
    for i in 0..200 {
        let e = app.world.spawn();
        app.world.insert_component(e, Tag("mover".to_owned()));
        let phase = (i as f32) * 0.17;
        let radius = 4.0 + (i % 15) as f32;
        app.world
            .insert_component(e, Transform3D::from_xyz(radius, 1.0, 0.0));
        app.world
            .insert_component(e, Mesh3D::new(MeshShape3D::Sphere, Material3D::default()));
        let mut props = serde_json::Map::new();
        props.insert("phase".to_owned(), serde_json::json!(phase));
        props.insert("radius".to_owned(), serde_json::json!(radius));
        props.insert("raycast".to_owned(), serde_json::json!(i < 16));
        app.world.insert_component(
            e,
            ScriptComponents(vec![ScriptAttachment {
                component: "Orbiter".to_owned(),
                props,
            }]),
        );

        if i < 50 {
            let child = app.world.spawn();
            app.world
                .insert_component(child, Transform3D::from_xyz(0.0, 0.8, 0.0));
            app.world
                .insert_component(child, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
            set_parent(&mut app.world, child, Some(e), KeepTransform::Local).unwrap();
        }
    }

    // 60 dynamic physics rigid bodies
    for i in 0..60 {
        let e = app.world.spawn();
        let gx = (i % 10) as f32 * 1.5 - 7.5;
        let gz = (i / 10) as f32 * 1.5 - 4.5;
        app.world
            .insert_component(e, Transform3D::from_xyz(gx, 3.0 + (i % 4) as f32, gz));
        app.world
            .insert_component(e, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
        app.world.insert_component(
            e,
            Body {
                kind: BodyKind::Dynamic,
                ..Default::default()
            },
        );
        app.world.insert_component(
            e,
            Collider3D {
                shape: ColliderShape3D::Box {
                    half_extents: Vec3::splat(0.4),
                },
                ..Default::default()
            },
        );
    }

    // 24 point lights + 8 spot lights
    for i in 0..24 {
        let e = app.world.spawn();
        let angle = (i as f32) * std::f32::consts::TAU / 24.0;
        app.world.insert_component(
            e,
            Transform3D::from_xyz(angle.cos() * 14.0, 3.0, angle.sin() * 14.0),
        );
        app.world.insert_component(
            e,
            PointLight {
                color: Color::rgb(1.0, 0.85, 0.6),
                intensity: 20.0,
                radius: 12.0,
                shadows: i < 2,
                shadow_depth_bias: 0.02,
                shadow_normal_bias: 0.02,
            },
        );
    }
    for i in 0..8 {
        let e = app.world.spawn();
        let angle = (i as f32) * std::f32::consts::TAU / 8.0;
        app.world.insert_component(
            e,
            Transform3D::from_xyz(angle.cos() * 10.0, 6.0, angle.sin() * 10.0),
        );
        app.world.insert_component(
            e,
            SpotLight {
                color: Color::rgb(0.6, 0.8, 1.0),
                intensity: 30.0,
                range: 18.0,
                inner_angle: 0.3,
                outer_angle: 0.6,
                shadows: i < 2,
                shadow_depth_bias: 0.02,
                shadow_normal_bias: 0.02,
            },
        );
    }

    app.startup();
    (app, script_dir)
}

fn main() {
    println!("Phi Engine CPU Frame Time Benchmark (release/bench profile)");

    // 1. Lampwarden (real 3D game with physics, QuickJS, HUD, lights)
    {
        let mut app = load_example("examples/lampwarden", Some("scenes/main.scn"));
        run_bench("lampwarden", &mut app, WARM_UP, MEASURE_FRAMES, |_, i| {
            let mut input = ReplayInput::default();
            let t = (i as f32) * 0.05;
            input.axes.insert("move_x".to_owned(), t.sin());
            input.axes.insert("move_forward".to_owned(), t.cos());
            input.actions.insert("light".to_owned(), i % 30 < 15);
            input
        });
    }

    // 2. Neon Survivors (real 2D game with waves, enemies, projectiles, particles)
    {
        let mut app = load_example("examples/neon_survivors", None);
        run_bench("neon_survivors", &mut app, 300, MEASURE_FRAMES, |_, i| {
            let mut input = ReplayInput::default();
            let t = (i as f32) * 0.04;
            input.axes.insert("move_x".to_owned(), t.cos());
            input.axes.insert("move_y".to_owned(), t.sin());
            input
        });
    }

    // 3. Crystal Runner 3D (real 3D game)
    {
        let mut app = load_example("examples/crystal_runner_3d", None);
        run_bench(
            "crystal_runner_3d",
            &mut app,
            WARM_UP,
            MEASURE_FRAMES,
            |_, i| {
                let mut input = ReplayInput::default();
                let t = (i as f32) * 0.05;
                input.axes.insert("move_x".to_owned(), t.sin());
                input.axes.insert("move_y".to_owned(), t.cos());
                input
            },
        );
    }

    // 4. Scaled 1,000-entity 3D + physics + lights + scripting stress scene
    {
        let (mut app, script_dir) = build_stress_1000_3d();
        run_bench(
            "stress_1000_3d",
            &mut app,
            WARM_UP,
            MEASURE_FRAMES,
            |_, _| ReplayInput::default(),
        );
        let _ = std::fs::remove_dir_all(script_dir);
    }
}
