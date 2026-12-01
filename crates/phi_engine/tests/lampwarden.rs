//! Plays Lampwarden without a window, through the actions and axes in its `phi.toml`.

use std::path::Path;

use phi_core::{App, Entity, Name, Transform3D, Vec3};
use phi_engine::LoadedProject;
use phi_input::InputState;
use phi_script::ScriptRuntime;

const FRAME: f32 = 1.0 / 60.0;

struct Game {
    app: App,
}

impl Game {
    fn start() -> Self {
        let project = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden");
        let mut app = LoadedProject::load(project)
            .expect("the project loads")
            .build_app(true)
            .expect("the scene loads");
        app.startup();
        let mut game = Self { app };
        game.run(FRAME);
        game
    }

    /// Advances the game and fails on the first script error.
    fn run(&mut self, seconds: f32) {
        for _ in 0..(seconds / FRAME).round() as u32 {
            self.app.tick(FRAME);
            let runtime = self.app.world.get_resource::<ScriptRuntime>().unwrap();
            assert!(runtime.last_error.is_none(), "{:?}", runtime.last_error);
        }
    }

    fn input(&mut self) -> &mut InputState {
        self.app.world.get_resource_mut::<InputState>().unwrap()
    }

    fn walk(&mut self, x: f32, z: f32) {
        self.input().set_synthetic_axis("move_x", x);
        self.input().set_synthetic_axis("move_z", z);
    }

    fn hold(&mut self, action: &str, held: bool) {
        self.input().set_synthetic_action(action, held);
    }

    fn entity(&self, name: &str) -> Entity {
        self.app
            .world
            .query::<Name>()
            .into_iter()
            .find_map(|(entity, found)| (found.0 == name).then_some(entity))
            .unwrap_or_else(|| panic!("the scene has no entity named {name}"))
    }

    fn position(&self, name: &str) -> Vec3 {
        self.app
            .world
            .get_component::<Transform3D>(self.entity(name))
            .unwrap()
            .position
    }
}

#[test]
fn the_warden_walks_until_a_wall_stops_it() {
    let mut game = Game::start();
    let start = game.position("Warden");

    game.walk(1.0, 0.0);
    game.run(1.0);
    let after_one_second = game.position("Warden");
    assert!(after_one_second.x > start.x + 2.0);
    assert!((after_one_second.z - start.z).abs() < 0.01);

    game.run(9.0);
    let wall = game.position("EastWall");
    let stopped = game.position("Warden");
    assert!(stopped.x < wall.x, "the warden went through the wall");

    game.run(1.0);
    assert!((game.position("Warden").x - stopped.x).abs() < 0.01);
}

#[test]
fn sprinting_is_faster_than_walking() {
    let distance = |sprint: bool| {
        let mut game = Game::start();
        let start = game.position("Warden");
        game.hold("sprint", sprint);
        game.walk(0.0, 1.0);
        game.run(1.0);
        game.position("Warden").distance(start)
    };

    assert!(distance(true) > distance(false) * 1.25);
}
