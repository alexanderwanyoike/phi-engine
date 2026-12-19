//! Scripts spawn entities with particles, and the four script controls of the particles spike
//! card run with the real simulation.

#![cfg(all(not(target_arch = "wasm32"), feature = "live_tools"))]

mod script_particles_game;

use phi_core::{App, Color, Name, Transform3D, Vec3};
use phi_particles::ParticleStore;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{Camera3D, Environment, Particles, ParticlesState};
use serde_json::{json, Value};

use script_particles_game::*;

#[test]
fn script_spawns_one_shot_burst_that_despawns() {
    let mut app = start_scene(vec![entity("Spawner", &["HitSpawner"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    let hit = named(&app, "Hit");
    let spawned = app.world.get_component::<Particles>(hit).cloned();
    assert!(spawned.is_some(), "the spawned entity has particles");
    let spawned = spawned.unwrap();
    assert!(spawned.despawn_when_done);
    assert_eq!(spawned.tint, Color::rgba(1.0, 0.5, 0.25, 1.0));
    wait_for(&mut app, HIT_SPARK);
    app.step_frames(1, DT);
    assert_eq!(counts(&app, "Hit"), vec![24]);
    // The burst ends at 0.1 s and its shards live 0.25 s, so the entity goes after 0.35 s.
    app.step_frames(24, DT);
    assert!(
        !app.world.is_alive(hit),
        "the burst despawns its entity when it is done"
    );
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app).last(), Some(&Value::from("the hit is gone")));
}

#[test]
fn a_spawned_entity_gives_its_particles_to_scripts() {
    let mut app = start_scene(vec![entity("Spawner", &["SparkSpawner"])]);
    app.step_frames(1, DT);
    wait_for(&mut app, RIFT_SPARKS);
    app.step_frames(2, DT);
    assert_eq!(script_error(&app), None);
    let report = |update: u32, count: u32| {
        json!({
            "update": update, "effect": RIFT_SPARKS, "playing": true,
            "tint": [0.5, 0.5, 1, 1], "count": count,
        })
    };
    // Before the effect loads, the script knows no emitter and gives a count of 0.
    assert_eq!(
        reports(&app),
        vec![report(1, 0), report(2, 0), report(3, 10)]
    );
}

#[test]
fn wrong_spawn_particles_throw_at_the_call() {
    let mut app = start_scene(vec![entity("Spawner", &["SpawnErrors"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert!(app.world.query::<Particles>().into_iter().next().is_none());
}

#[test]
fn rust_refuses_a_spawn_with_an_unknown_emitter() {
    let mut app = start(&[("Wraith", WRAITH_INK, &["BadEmitterSpawner"])]);
    app.step_frames(1, DT);
    let error = script_error(&app).unwrap_or_default();
    let expected = "script spawn -1 particles: Particles of assets/effects/wraith-ink.vfx has no \
                    emitter 'trial'. Did you mean 'trail'?";
    assert!(error.contains(expected), "{error}");
    assert!(app
        .world
        .query::<Name>()
        .into_iter()
        .all(|(_, name)| name.0 != "BadInk"));
    app.step_frames(1, DT);
    assert_eq!(reports(&app), vec![json!({ "alive": false })]);
}

/// The angle in degrees between each velocity and the up axis, and the speed.
fn angles_and_speeds(store: &ParticleStore) -> Vec<(f32, f32)> {
    store
        .velocities()
        .iter()
        .map(|velocity| {
            (
                velocity.angle_between(Vec3::Y).to_degrees(),
                velocity.length(),
            )
        })
        .collect()
}

#[test]
fn a_script_compresses_the_plume_and_gives_it_back() {
    let mut app = start(&[("Wraith", WRAITH_INK, &["PlumeBreath"])]);
    app.step_frames(2, DT);
    assert_eq!(script_error(&app), None);
    let compressed = angles_and_speeds(store(&app, "Wraith", 0));
    assert_eq!(compressed.len(), 20);
    for (angle, speed) in compressed {
        assert!(
            angle <= 6.0 + 1e-3 && (0.1..=0.2 + 1e-6).contains(&speed),
            "{angle} {speed}"
        );
    }
    app.step_frames(2, DT);
    assert_eq!(script_error(&app), None);
    let given_back = angles_and_speeds(store(&app, "Wraith", 0));
    assert_eq!(given_back.len(), 20);
    for (angle, speed) in &given_back {
        assert!(
            *angle <= 30.0 + 1e-3 && (0.5..=1.0 + 1e-6).contains(speed),
            "{angle} {speed}"
        );
    }
    assert!(
        given_back.iter().any(|(angle, _)| *angle > 6.0),
        "the plume is wide again"
    );
}

#[test]
fn a_script_trail_starts_and_stops_during_a_dash() {
    let mut app = start(&[("Dasher", DASH_TRAIL, &["DashTrail"])]);
    let mut counts_by_step = Vec::new();
    for _ in 0..7 {
        app.step_frames(1, DT);
        counts_by_step.push(store(&app, "Dasher", 0).len());
    }
    assert_eq!(script_error(&app), None);
    // The dasher moves one unit in each step. The trail emits in steps 2, 3 and 4.
    assert_eq!(counts_by_step, vec![0, 8, 16, 24, 24, 24, 24]);
    // The trail stays in the world along the path of the dash, one particle each 1/8 unit.
    let xs: Vec<f32> = store(&app, "Dasher", 0)
        .positions()
        .iter()
        .map(|position| position.x)
        .collect();
    let path: Vec<f32> = (9..=32).map(|step| step as f32 / 8.0).collect();
    assert_eq!(xs, path);
}

/// The x of the emitter, and the x of each particle in the space of its emitter, after the
/// script moved the emitter for three steps.
fn moved(effect: &str) -> (f32, Vec<f32>) {
    let mut app = start(&[("Drift", effect, &["Mover"])]);
    app.step_frames(3, DT);
    assert_eq!(script_error(&app), None);
    let emitter = app
        .world
        .get_component::<Transform3D>(named(&app, "Drift"))
        .unwrap()
        .position
        .x;
    let xs = store(&app, "Drift", 0)
        .positions()
        .iter()
        .map(|position| position.x)
        .collect();
    (emitter, xs)
}

#[test]
fn a_moving_emitter_keeps_local_particles_with_it_and_leaves_world_particles() {
    // The local particles stay at their emitter, which is now at x = 6.
    assert_eq!(moved(DRIFT_LOCAL), (6.0, vec![0.0; 8]));
    // The world particles stay where the burst put them in the first step, at x = 2.
    assert_eq!(moved(DRIFT_WORLD), (6.0, vec![2.0; 8]));
}

/// The entity of `entity()` at `position`.
fn placed(name: &str, effect: Option<&str>, components: &[&str], position: [f32; 3]) -> Value {
    let mut placed = entity(name, components);
    placed["transform3d"]["position"] = json!(position);
    if let Some(effect) = effect {
        placed["particles"] = json!({ "effect": effect });
    }
    placed
}

/// The count and the bounds of the pixels of one colour in a 480 x 270 frame.
#[derive(Debug)]
struct ColourBox {
    count: usize,
    bounds: [usize; 4],
}

impl ColourBox {
    /// True when the bounds are in `[left, top, right, bottom]`.
    fn inside(&self, area: [usize; 4]) -> bool {
        let [left, top, right, bottom] = self.bounds;
        left >= area[0] && top >= area[1] && right <= area[2] && bottom <= area[3]
    }
}

fn colour_box(pixels: &[u8], test: fn(&[u8]) -> bool) -> ColourBox {
    let mut found = ColourBox {
        count: 0,
        bounds: [usize::MAX, usize::MAX, 0, 0],
    };
    for (index, pixel) in pixels.chunks_exact(4).enumerate() {
        if test(pixel) {
            let (x, y) = (index % 480, index / 480);
            let [left, top, right, bottom] = &mut found.bounds;
            *left = (*left).min(x);
            *top = (*top).min(y);
            *right = (*right).max(x);
            *bottom = (*bottom).max(y);
            found.count += 1;
        }
    }
    found
}

/// The plume, the dash trail and a spawned hit burst in one frame of the headless renderer.
#[test]
fn the_script_controls_draw_with_no_display() {
    let mut app = start_scene(vec![
        placed(
            "Wraith",
            Some(WRAITH_INK),
            &["PlumeBreath"],
            [-2.5, 0.0, 0.0],
        ),
        placed(
            "Dasher",
            Some(DASH_TRAIL),
            &["DashTrail"],
            [-1.0, -1.5, 0.0],
        ),
        placed("Spawner", None, &["HitSpawner"], [0.0, 0.0, 0.0]),
    ]);
    app.world.insert_resource(Camera3D {
        position: Vec3::new(0.0, -0.3, 4.0),
        target: Vec3::new(0.0, -0.3, 0.0),
        fov_y_degrees: 60.0,
        ..Default::default()
    });
    app.world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_horizon_glow: Color::BLACK,
        ..Default::default()
    });
    app.step_frames(1, DT);
    wait_for(&mut app, HIT_SPARK);
    app.step_frames(11, DT);
    assert_eq!(script_error(&app), None);
    let folder = tempfile::tempdir().unwrap();
    let mut rpc = RpcDispatcher::new(480, 270, ProjectFolder::new(folder.path()));
    let capture = rpc
        .dispatch(
            &mut app,
            "render.capture",
            json!({ "file_name": "script-controls.png" }),
        )
        .unwrap();
    let saved = capture["saved_path"].as_str().unwrap();
    if let Some(dir) = std::env::var_os("PHI_PARTICLE_CAPTURE_DIR") {
        std::fs::copy(
            saved,
            std::path::Path::new(&dir).join("script-controls.png"),
        )
        .unwrap();
    }
    let pixels = image::open(saved).unwrap().to_rgba8().into_raw();
    let orange = colour_box(&pixels, |p| p[0] > 150 && p[0] > p[2].saturating_add(40));
    let cyan = colour_box(&pixels, |p| p[2] > 150 && p[1] > 120 && p[0] < 120);
    let purple = colour_box(&pixels, |p| p[2] > 150 && p[0] > 100 && p[1] < 120);
    // The burst glows with bloom above the centre, at (0, 1, 0).
    assert!(orange.count > 2000, "{orange:?}");
    assert!(orange.inside([180, 0, 310, 130]), "{orange:?}");
    // The trail is a thin line from x = 0 to x = 3 at y = -1.5.
    assert!(cyan.count > 150, "{cyan:?}");
    assert!(cyan.inside([230, 195, 430, 215]), "{cyan:?}");
    // The plume is a small fan at (-2.5, 0, 0).
    assert!(purple.count >= 15, "{purple:?}");
    assert!(purple.inside([75, 95, 115, 130]), "{purple:?}");
}

#[test]
fn a_spawn_before_the_effect_loads_reports_bad_emitters_in_the_state() {
    let mut app = start_scene(vec![entity("Spawner", &["LateCheckSpawner"])]);
    app.step_frames(1, DT);
    assert_eq!(
        script_error(&app),
        None,
        "Rust cannot check the names before the load"
    );
    wait_for(&mut app, HIT_SPARK);
    app.step_frames(1, DT);
    let state = |name: &str| {
        app.world
            .get_component::<ParticlesState>(named(&app, name))
            .cloned()
            .unwrap()
    };
    let late_name = state("LateName");
    let error = late_name.error.unwrap_or_default();
    assert!(error.contains("has no emitter \"sharsd\""), "{error}");
    let late_image = state("LateImage");
    let error = late_image.error.unwrap_or_default();
    assert!(error.contains("give image or shape, not both"), "{error}");
    // The emitters keep the values of the file, so each burst spawns its 24 shards.
    assert_eq!(counts(&app, "LateName"), vec![24]);
    assert_eq!(counts(&app, "LateImage"), vec![24]);
}

/// The errors that the `ErrorProbe` reported for the spark `name`, in order.
fn reported_errors(app: &App, name: &str) -> Vec<Value> {
    reports(app)
        .into_iter()
        .filter(|report| report["entity"] == name)
        .map(|report| {
            report
                .get("error")
                .cloned()
                .unwrap_or(json!("no error field"))
        })
        .collect()
}

#[test]
fn a_script_reads_the_particles_error_and_a_reset_clears_it() {
    let mut app = start_scene(vec![entity("Probe", &["ErrorProbe"])]);
    app.step_frames(1, DT);
    assert_eq!(reported_errors(&app, "LateName"), vec![Value::Null]);
    assert_eq!(reported_errors(&app, "LateImage"), vec![Value::Null]);
    wait_for(&mut app, HIT_SPARK);
    app.step_frames(4, DT);
    assert_eq!(script_error(&app), None);

    // The particles reset takes away the patch of the unknown name, so the error clears.
    let late_name = reported_errors(&app, "LateName");
    assert_eq!(late_name.len(), 3, "{late_name:?}");
    let error = late_name[1].as_str().unwrap_or_default();
    assert!(error.contains("has no emitter \"sharsd\""), "{error}");
    assert_eq!(late_name[2], Value::Null);

    // The emitter reset takes the refused patch away, so the error clears.
    let late_image = reported_errors(&app, "LateImage");
    assert_eq!(late_image.len(), 3, "{late_image:?}");
    let error = late_image[1].as_str().unwrap_or_default();
    assert!(error.contains("give image or shape, not both"), "{error}");
    assert_eq!(late_image[2], Value::Null);
}
