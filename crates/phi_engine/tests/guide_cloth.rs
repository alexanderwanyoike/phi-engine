//! Plays the project of the website guide "Add cloth" without a window, so each code part of the
//! page runs in CI.

use std::path::Path;
use std::sync::Once;

use phi_core::{App, Entity, Name, Vec3};
use phi_engine::{check_names_file, LoadedProject, NamesFileState};
use phi_input::GamepadBackend;
use phi_scene::world_transform_3d;
use phi_script::ScriptRuntime;

// This test uses only a part of the model maker.
#[allow(dead_code)]
#[path = "../../phi_scene/tests/gltf_fixture/cloth_character.rs"]
mod cloth_character;

const PROJECT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/guides/cloth");
const DT: f32 = 1.0 / 60.0;
/// The rows of each tail in `prefabs/runner.pfb`.
const ROWS: usize = 5;
const PINNED_ROWS: usize = 2;
/// The torso part of the prefab: its radius, its offset from the bone, and half of its axis.
const TORSO_RADIUS: f32 = 0.13;
const TORSO_OFFSET: f32 = 0.2;
const TORSO_HALF_AXIS: f32 = 0.33 - TORSO_RADIUS;
/// The cloth tests let a particle centre go 6 mm into a part.
const DEEPEST: f32 = 0.006;
/// Half of the gap of the rows, so a tail on the torso has particle centres nearer than this.
const PARTICLE_RADIUS: f32 = 0.0125;
/// The free bones stay within 0.25 m of the neck. A teleport with no reset of the interpolation
/// pulls the tails to 0.33 m.
const MOST_FROM_NECK: f32 = 0.27;

/// The model is made in code, as in the browser fixtures. See `guide_ragdolls.rs` for the write
/// through a renamed file.
fn start() -> App {
    static MODEL: Once = Once::new();
    MODEL.call_once(|| {
        let models = Path::new(PROJECT).join("assets/models");
        std::fs::create_dir_all(&models).unwrap();
        let part = models.join(format!("runner.glb.{}.part", std::process::id()));
        std::fs::write(&part, cloth_character::cloth_character(ROWS)).unwrap();
        std::fs::rename(&part, models.join("runner.glb")).unwrap();
    });
    // The load writes a stale names file again, so the check comes first.
    assert_eq!(
        check_names_file(Path::new(PROJECT)).unwrap().state,
        NamesFileState::Current,
        "Run `phi types {PROJECT}` and commit the file."
    );
    let mut app = LoadedProject::load(PROJECT)
        .unwrap()
        .build_app(true)
        .unwrap();
    // A real gamepad on the test machine must not change the game.
    app.world.remove_resource::<GamepadBackend>();
    app
}

fn named(app: &App, name: &str) -> Entity {
    let names = app.world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found
        .unwrap_or_else(|| panic!("no entity has the name {name}"))
        .0
}

fn world_position(app: &App, entity: Entity) -> Vec3 {
    let transform = world_transform_3d(&app.world, entity).unwrap().0;
    transform.translation.into()
}

/// The free bones of the two tails.
fn free_bones(app: &App) -> Vec<Entity> {
    ['A', 'B']
        .iter()
        .flat_map(|&tail| cloth_character::tail_bones(tail, ROWS))
        .filter(|bone| {
            let row: usize = bone.split('_').nth(1).unwrap().parse().unwrap();
            row >= PINNED_ROWS
        })
        .map(|bone| named(app, &bone))
        .collect()
}

#[test]
fn the_tails_of_the_guide_touch_the_torso_and_go_with_a_teleport() {
    let mut app = start();
    let bones = free_bones(&app);
    let (runner, torso, neck) = (
        named(&app, "Runner"),
        named(&app, "Torso"),
        named(&app, "Neck"),
    );
    let mut largest_trail = 0.0_f32;
    let mut nearest_torso = f32::MAX;
    for step in 1..=150 {
        app.step_frames(1, DT);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.first_error(), None);
        let runner_at = world_position(&app, runner);
        let torso_at = world_position(&app, torso) + Vec3::Y * TORSO_OFFSET;
        let neck_at = world_position(&app, neck);
        for &bone in &bones {
            let at = world_position(&app, bone);
            let on_axis =
                torso_at + Vec3::Y * (at.y - torso_at.y).clamp(-TORSO_HALF_AXIS, TORSO_HALF_AXIS);
            let off_axis = (at - on_axis).length();
            assert!(
                off_axis > TORSO_RADIUS - DEEPEST,
                "step {step}: a free bone is {off_axis} m from the torso axis"
            );
            nearest_torso = nearest_torso.min(off_axis);
            let from_neck = at - neck_at;
            assert!(
                from_neck.length() < MOST_FROM_NECK,
                "step {step}: a free bone is {} m from the neck",
                from_neck.length()
            );
            if step < 60 {
                largest_trail = largest_trail.max(-from_neck.z);
            }
        }
        if step == 119 {
            assert!(runner_at.z > 1.5, "the runner runs {} m", runner_at.z);
        }
        if step == 120 {
            assert!(
                runner_at.z.abs() < 1e-4,
                "the respawn puts the runner at {runner_at}"
            );
        }
    }
    assert!(
        largest_trail > 0.2,
        "the tails trail only {largest_trail} m"
    );
    assert!(
        nearest_torso < TORSO_RADIUS + PARTICLE_RADIUS + 0.005,
        "the tails do not touch the torso: the nearest free bone is {nearest_torso} m from its axis"
    );
}
