//! Tests that the scripts get the button facts of the phase that they run in. `onFixedUpdate`
//! sees each press and release once, also when a frame has two fixed steps or none, and
//! `onUpdate` sees them in the frames.

use std::path::Path;

use phi_core::{App, Entity, Transform2D};
use phi_input::{InputPlugin, InputState, KeyCode};
use phi_scene::{ScenePlugin, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const FIXED_DT: f32 = 1.0 / 60.0;

/// What one phase saw of the jump action and the Space key.
#[derive(Debug, PartialEq)]
struct Seen {
    presses: f32,
    releases: f32,
    updates_with_space_down: f32,
}

/// The game with a `StepCounter` for `onFixedUpdate` and a `FrameCounter` for `onUpdate`.
struct Game {
    app: App,
    steps: Entity,
    frames: Entity,
}

impl Game {
    fn start() -> Self {
        Self::with_fixture("button_counter", "StepCounter", "FrameCounter")
    }

    fn with_fixture(fixture: &str, steps: &str, frames: &str) -> Self {
        let entry_file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(fixture)
            .join("index.ts");
        let mut app = App::new();
        app.add_plugin(ScenePlugin)
            .add_plugin(InputPlugin::default())
            .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry_file)));
        let steps = add(&mut app, steps);
        let frames = add(&mut app, frames);
        let mut game = Self { app, steps, frames };
        game.tick(FIXED_DT);
        game.tick(FIXED_DT);
        game
    }

    /// Runs one frame of `dt` seconds and fails on a script error.
    fn tick(&mut self, dt: f32) {
        self.app.tick(dt);
        let runtime = self.app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.last_error(), None);
    }

    fn input(&mut self) -> &mut InputState {
        self.app.world.get_resource_mut::<InputState>().unwrap()
    }

    fn seen(&self, counter: Entity) -> Seen {
        let counts = self.transform(counter);
        Seen {
            presses: counts.position.x,
            releases: counts.position.y,
            updates_with_space_down: counts.rotation,
        }
    }

    fn transform(&self, counter: Entity) -> &Transform2D {
        self.app
            .world
            .get_component::<Transform2D>(counter)
            .unwrap()
    }

    fn assert_answers(&self, steps: Answers, frames: Answers) {
        assert_eq!(
            Answers::from(self.transform(self.steps)),
            steps,
            "onFixedUpdate"
        );
        assert_eq!(
            Answers::from(self.transform(self.frames)),
            frames,
            "onUpdate"
        );
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Answers {
    down: bool,
    pressed: bool,
    released: bool,
    held_time: f32,
    held_for: bool,
    pressed_within: bool,
}

impl From<&Transform2D> for Answers {
    fn from(values: &Transform2D) -> Self {
        Self {
            down: values.position.x == 1.0,
            pressed: values.position.y == 1.0,
            released: values.rotation == 1.0,
            held_time: values.scale.x,
            held_for: values.scale.y == 1.0,
            pressed_within: values.z == 1.0,
        }
    }
}

fn add(app: &mut App, component: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_string(),
            props: serde_json::Map::new(),
        }]),
    );
    entity
}

#[test]
fn each_phase_sees_a_press_and_a_release_once_in_frames_with_two_fixed_steps() {
    let mut game = Game::start();

    game.input().set_synthetic_action("jump", true);
    game.tick(2.0 * FIXED_DT);
    game.input().set_synthetic_action("jump", false);
    game.tick(2.0 * FIXED_DT);

    let once = Seen {
        presses: 1.0,
        releases: 1.0,
        updates_with_space_down: 0.0,
    };
    assert_eq!(game.seen(game.steps), once, "onFixedUpdate");
    assert_eq!(game.seen(game.frames), once, "onUpdate");
}

#[test]
fn on_fixed_update_sees_the_press_of_a_frame_with_no_fixed_step() {
    let mut game = Game::start();

    game.input().set_synthetic_action("jump", true);
    game.tick(FIXED_DT / 2.0);
    game.tick(FIXED_DT / 2.0);

    let pressed = Seen {
        presses: 1.0,
        releases: 0.0,
        updates_with_space_down: 0.0,
    };
    assert_eq!(game.seen(game.steps), pressed, "onFixedUpdate");
    assert_eq!(game.seen(game.frames), pressed, "onUpdate");
}

#[test]
fn each_phase_sees_a_key_tap_of_a_frame_with_no_fixed_step() {
    let mut game = Game::start();

    game.input().set_key(KeyCode::Space, true);
    game.tick(FIXED_DT / 2.0);
    game.input().set_key(KeyCode::Space, false);
    game.tick(FIXED_DT / 2.0);

    assert_eq!(
        game.seen(game.steps).updates_with_space_down,
        1.0,
        "onFixedUpdate"
    );
    assert_eq!(
        game.seen(game.frames).updates_with_space_down,
        1.0,
        "onUpdate"
    );
}

#[test]
fn key_values_match_key_codes_in_order() {
    let mut game = Game::start();
    let entity = add(&mut game.app, "KeyVocabulary");
    let scripts = game
        .app
        .world
        .get_component_mut::<ScriptComponents>(entity)
        .unwrap();
    scripts.0[0].props.insert(
        "expected".to_owned(),
        serde_json::json!(KeyCode::ALL.as_slice()),
    );
    game.tick(FIXED_DT);
    assert_eq!(game.transform(entity).position.x, 1.0);
}

#[test]
fn both_phases_read_the_key_time_from_fixed_steps() {
    let mut game = Game::start();
    game.input().set_key(KeyCode::Space, true);
    game.tick(2.0 * FIXED_DT);
    assert_eq!(
        game.transform(game.steps).scale.x,
        FIXED_DT,
        "onFixedUpdate"
    );
    assert_eq!(game.transform(game.frames).scale.x, FIXED_DT, "onUpdate");

    game.input().set_key(KeyCode::Space, false);
    game.tick(FIXED_DT);
    assert_eq!(game.transform(game.steps).scale.x, 0.0, "onFixedUpdate");
    assert_eq!(game.transform(game.frames).scale.x, 0.0, "onUpdate");
}

#[test]
fn action_times_use_whole_steps_in_both_phases() {
    let mut game = Game::with_fixture("press_questions", "StepReader", "FrameReader");
    let up = Answers::default();
    game.assert_answers(up, up);

    game.input().set_synthetic_action("jump", true);
    game.tick(2.0 * FIXED_DT);
    let before = Answers {
        down: true,
        held_time: FIXED_DT,
        pressed_within: true,
        ..up
    };
    game.assert_answers(
        before,
        Answers {
            pressed: true,
            ..before
        },
    );

    game.tick(FIXED_DT);
    let at = Answers {
        held_time: 2.0 * FIXED_DT,
        held_for: true,
        ..before
    };
    game.assert_answers(at, at);

    game.tick(FIXED_DT);
    let after = Answers {
        held_time: 3.0 * FIXED_DT,
        pressed_within: false,
        ..at
    };
    game.assert_answers(after, after);
}

#[test]
fn an_action_tap_without_a_fixed_step_starts_its_time_on_the_next_step() {
    let mut game = Game::with_fixture("press_questions", "StepReader", "FrameReader");
    let up = Answers::default();

    game.input().set_synthetic_action("jump", true);
    game.tick(FIXED_DT / 2.0);
    game.assert_answers(
        up,
        Answers {
            down: true,
            pressed: true,
            ..up
        },
    );

    game.input().set_synthetic_action("jump", false);
    game.tick(FIXED_DT / 2.0);
    let recent = Answers {
        pressed_within: true,
        ..up
    };
    game.assert_answers(
        Answers {
            down: true,
            pressed: true,
            ..recent
        },
        Answers {
            released: true,
            ..recent
        },
    );

    game.tick(FIXED_DT);
    game.assert_answers(
        Answers {
            released: true,
            ..recent
        },
        recent,
    );
}
