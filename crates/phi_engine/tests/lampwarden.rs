//! Plays Lampwarden without a window, through the actions and axes in its `phi.toml`.

mod support;

use std::collections::{HashMap, HashSet};
use std::path::Path;

use phi_core::{App, Entity, Name, Tag, Transform3D, Vec2, Vec3};
use phi_engine::ui::Anchor;
use phi_engine::LoadedProject;
use phi_input::{GamepadAxis, GamepadButton, InputState, KeyCode};
use phi_scene::{Camera3D, PointLight, ScriptComponents};
use phi_script::ScriptRuntime;
use serde_json::Value;
use support::Screen;

const FRAME: f32 = 1.0 / 60.0;
const LAMPS: [&str; 5] = ["Lamp1", "Lamp2", "Lamp3", "Lamp4", "Lamp5"];

struct Game {
    app: App,
}

impl Game {
    fn start() -> Self {
        Self::start_with(|_| {})
    }

    /// Starts with no Glooms, for tests of the other rules.
    fn start_without_glooms() -> Self {
        Self::start_with(|app| {
            set_property(app, "Night", "glooms", 0.into());
            set_property(app, "Night", "extraGloomsEachNight", 0.into());
        })
    }

    fn start_with(change_scene: impl FnOnce(&mut App)) -> Self {
        let mut app = LoadedProject::load(project_dir())
            .expect("the project loads")
            .build_app(true)
            .expect("the scene loads");
        change_scene(&mut app);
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
            assert!(runtime.last_error().is_none(), "{:?}", runtime.last_error());
        }
    }

    fn input(&mut self) -> &mut InputState {
        self.app.world.get_resource_mut::<InputState>().unwrap()
    }

    fn walk(&mut self, x: f32, z: f32) {
        self.input().set_synthetic_axis("move_x", x);
        self.input().set_synthetic_axis("move_forward", -z);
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

    /// Walks in a straight line until the warden is this close to the target.
    fn walk_to(&mut self, target: &str, distance: f32) {
        self.walk_to_point(self.position(target), distance);
    }

    fn walk_to_point(&mut self, goal: Vec3, distance: f32) {
        for _ in 0..600 {
            let mut offset = goal - self.position("Warden");
            offset.y = 0.0;
            if offset.length() <= distance {
                self.walk(0.0, 0.0);
                self.run(0.5);
                return;
            }
            let direction = offset.normalize();
            self.walk(direction.x, direction.z);
            self.run(FRAME);
        }
        panic!("the warden did not reach {goal} in 10 seconds");
    }

    /// The texts, bars and icons of all the visible layers.
    fn screen(&self) -> Screen {
        Screen::read(&self.app, None)
    }

    /// The first bar on the screen shows the lantern oil, from 0 to 1.
    fn oil(&self) -> f32 {
        *self
            .screen()
            .bars
            .first()
            .expect("the screen shows the oil")
    }

    /// The status message in the center of the screen, such as the result of a night.
    fn message(&self) -> String {
        Screen::read(&self.app, Some(Anchor::Center))
            .texts
            .join(" ")
    }

    /// True while the player plays this night, with no message on the screen.
    fn is_playing_night(&self, night: usize) -> bool {
        self.message().is_empty() && self.screen().shows(&format!("Night {night} of 3"))
    }

    fn glooms(&self) -> Vec<Vec3> {
        self.app
            .world
            .query::<Tag>()
            .into_iter()
            .filter(|(_, tag)| tag.0 == "gloom")
            .map(|(entity, _)| {
                self.app
                    .world
                    .get_component::<Transform3D>(entity)
                    .unwrap()
                    .position
            })
            .collect()
    }

    fn nearest_gloom_to(&self, name: &str) -> f32 {
        let center = self.position(name);
        self.glooms()
            .into_iter()
            .map(|gloom| Vec2::new(gloom.x - center.x, gloom.z - center.z).length())
            .fold(f32::INFINITY, f32::min)
    }

    /// Plays one frame in the way that a careful player would.
    /// It refills the lantern early, lights the nearest dark lamp and sprints away from Glooms.
    fn play_a_frame(&mut self, is_refilling: &mut bool) {
        let warden = self.position("Warden");
        let ground_distance = |target: Vec3| Vec2::new(target.x - warden.x, target.z - warden.z);

        if self.oil() < 0.45 {
            *is_refilling = true;
        } else if self.oil() > 0.98 {
            *is_refilling = false;
        }

        let lamp = LAMPS
            .into_iter()
            .filter(|lamp| self.brightness(lamp) == 0.0)
            .min_by(|a, b| {
                let a = ground_distance(self.position(a)).length();
                let b = ground_distance(self.position(b)).length();
                a.total_cmp(&b)
            });
        let (goal, stop_distance) = match lamp {
            Some(lamp) if !*is_refilling => (self.position(lamp), 1.5),
            _ => (self.position("Hearth"), 2.2),
        };

        let offset = ground_distance(goal);
        let has_arrived = offset.length() <= stop_distance;
        let direction = if has_arrived {
            Vec2::ZERO
        } else {
            around_hearth(offset.normalize(), ground_distance(self.position("Hearth")))
        };
        let gloom_is_near = self.nearest_gloom_to("Warden") < 3.0;
        self.walk(direction.x, direction.y);
        self.hold("light", has_arrived && !*is_refilling);
        self.hold("sprint", gloom_is_near && !has_arrived);
        self.run(FRAME);
    }

    /// Lets the Glooms hunt the warden, and returns the fastest speed of a Gloom in units each
    /// second.
    fn fastest_hunting_gloom(&mut self, seconds: f32) -> f32 {
        self.walk_to("Lamp2", 3.0);
        let mut fastest: f32 = 0.0;
        for _ in 0..(seconds / FRAME).round() as u32 {
            let before = self.glooms();
            self.run(FRAME);
            for (old, new) in before.iter().zip(self.glooms()) {
                let moved = Vec2::new(new.x - old.x, new.z - old.z).length();
                fastest = fastest.max(moved / FRAME);
            }
        }
        fastest
    }

    /// Walks to the lamp and holds the light action until the lamp burns.
    fn light(&mut self, lamp: &str) {
        self.walk_to(lamp, 1.4);
        self.hold("light", true);
        self.run(1.5);
        self.hold("light", false);
    }

    /// Lights each lamp, and goes back to the hearth after each one.
    fn light_every_lamp(&mut self) {
        for lamp in LAMPS {
            self.light(lamp);
            self.walk_to("Hearth", 2.0);
            self.run(2.0);
        }
    }

    /// Lights the lamp and returns how much of its light it loses each second.
    fn dimming_of_a_new_flame(&mut self, lamp: &str) -> f32 {
        self.light(lamp);
        let start = self.brightness(lamp);
        self.run(3.0);
        (start - self.brightness(lamp)) / 3.0
    }

    /// Releases the light action, and then holds it, as a player does to start again.
    fn start_again(&mut self) {
        self.walk(0.0, 0.0);
        self.hold("light", false);
        self.run(1.2);
        self.hold("light", true);
        self.run(0.2);
        self.hold("light", false);
    }

    fn brightness(&self, name: &str) -> f32 {
        self.app
            .world
            .get_component::<PointLight>(self.entity(name))
            .unwrap()
            .intensity
    }
}

/// Turns to one side when the hearth is directly in front of the warden.
fn around_hearth(direction: Vec2, to_hearth: Vec2) -> Vec2 {
    let is_in_front = direction.dot(to_hearth.normalize()) > 0.5;
    if to_hearth.length() > 1.9 || !is_in_front {
        return direction;
    }
    let side = to_hearth.perp().normalize();
    if side.dot(direction) < 0.0 {
        -side
    } else {
        side
    }
}

/// Changes a script property in the loaded scene before the scripts start.
fn set_property(app: &mut App, component: &str, property: &str, value: Value) {
    let entities: Vec<Entity> = app
        .world
        .query::<ScriptComponents>()
        .into_iter()
        .filter(|(_, scripts)| scripts.0.iter().any(|s| s.component == component))
        .map(|(entity, _)| entity)
        .collect();
    for entity in entities {
        let scripts = app
            .world
            .get_component_mut::<ScriptComponents>(entity)
            .unwrap();
        for script in scripts.0.iter_mut().filter(|s| s.component == component) {
            script.props.insert(property.to_string(), value.clone());
        }
    }
}

#[test]
fn the_warden_walks_until_a_wall_stops_it() {
    let mut game = Game::start_without_glooms();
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
        let mut game = Game::start_without_glooms();
        let start = game.position("Warden");
        game.hold("sprint", sprint);
        game.walk(0.0, 1.0);
        game.run(1.0);
        game.position("Warden").distance(start)
    };

    assert!(distance(true) > distance(false) * 1.25);
}

#[test]
fn the_lantern_uses_oil_and_sprinting_uses_more() {
    let oil_used = |sprint: bool| {
        let mut game = Game::start_without_glooms();
        game.walk_to("Lamp2", 4.0);
        let before = game.oil();
        game.hold("sprint", sprint);
        game.walk(0.0, -1.0);
        game.run(1.0);
        before - game.oil()
    };

    let walking = oil_used(false);
    assert!(walking > 0.0);
    assert!(oil_used(true) > walking * 1.5);
}

#[test]
fn the_hearth_refills_the_lantern() {
    let mut game = Game::start_without_glooms();
    game.walk_to("Lamp2", 4.0);
    let away = game.oil();
    assert!(away < 0.95);

    game.walk_to("Hearth", 2.0);
    game.run(4.0);
    assert!(game.oil() > 0.99);
}

#[test]
fn holding_light_beside_a_lamp_lights_it_and_uses_oil() {
    let mut game = Game::start_without_glooms();
    assert_eq!(game.brightness("Lamp2"), 0.0);

    game.hold("light", true);
    game.run(2.0);
    assert_eq!(game.brightness("Lamp2"), 0.0, "the warden is too far away");
    game.hold("light", false);

    game.walk_to("Lamp2", 1.4);
    let before = game.oil();
    game.run(1.5);
    let used_by_waiting = before - game.oil();
    assert_eq!(game.brightness("Lamp2"), 0.0, "the action is not held");

    let before = game.oil();
    game.hold("light", true);
    game.run(1.5);
    assert!(game.brightness("Lamp2") > 0.0);
    assert!(before - game.oil() > used_by_waiting * 2.0);
}

#[test]
fn a_lamp_becomes_dim_and_then_goes_out() {
    let mut game = Game::start_without_glooms();
    game.light("Lamp2");
    let bright = game.brightness("Lamp2");

    game.walk_to("Hearth", 2.0);
    game.run(25.0);
    let dim = game.brightness("Lamp2");
    assert!(dim > 0.0 && dim < bright);

    game.run(40.0);
    assert_eq!(game.brightness("Lamp2"), 0.0);
}

#[test]
fn a_gloom_hunts_the_warden_in_the_dark_and_takes_oil() {
    let mut game = Game::start();
    game.run(0.1);
    assert_eq!(game.glooms().len(), 3);

    game.walk_to("Lamp2", 3.0);
    let mut biggest_loss_in_a_frame: f32 = 0.0;
    for _ in 0..600 {
        let before = game.oil();
        game.run(FRAME);
        biggest_loss_in_a_frame = biggest_loss_in_a_frame.max(before - game.oil());
    }
    assert!(biggest_loss_in_a_frame > 0.1, "no gloom reached the warden");
}

#[test]
fn glooms_do_not_enter_the_light_of_the_hearth_or_a_burning_lamp() {
    let mut game = Game::start();
    game.run(0.1);
    assert_eq!(game.glooms().len(), 3);

    // The Glooms cannot see the hearth from their gates, so the warden must lead them to it.
    game.walk_to("Lamp2", 6.0);
    game.walk_to("Hearth", 2.0);
    let mut closest = f32::INFINITY;
    for _ in 0..900 {
        game.run(FRAME);
        closest = closest.min(game.nearest_gloom_to("Hearth"));
    }
    assert!(closest > 3.0, "a gloom entered the light: {closest}");
    assert!(closest < 6.0, "no gloom came near the light: {closest}");
    assert!(game.oil() > 0.99);

    game.light("Lamp2");
    assert!(game.brightness("Lamp2") > 0.0);
    game.run(2.0);
    for _ in 0..600 {
        game.run(FRAME);
        assert!(game.nearest_gloom_to("Lamp2") > 3.0);
    }
}

#[test]
fn an_empty_lantern_ends_the_night_until_the_player_starts_again() {
    let mut game = Game::start_without_glooms();
    game.walk_to("Lamp2", 3.0);
    game.hold("light", true);
    game.run(45.0);
    assert!(game.message().contains("went out"), "{}", game.message());

    let position = game.position("Warden");
    game.walk(1.0, 0.0);
    game.run(2.0);
    assert!(game.position("Warden").distance(position) < 0.01);
    assert!(
        game.message().contains("went out"),
        "the player must release the action first"
    );

    game.walk(0.0, 0.0);
    game.hold("light", false);
    game.run(0.2);
    game.hold("light", true);
    game.run(0.2);
    assert!(game.is_playing_night(1), "{}", game.screen());
    assert!(game.oil() > 0.95);
}

#[test]
fn dawn_starts_a_harder_night_after_all_five_lamps_burn() {
    let mut game = Game::start();
    let first_night = game.glooms().len();
    let first_speed = game.fastest_hunting_gloom(2.0);
    let mut is_refilling = false;
    for _ in 0..60 * 120 {
        game.play_a_frame(&mut is_refilling);
        if game.message().contains("Dawn") {
            break;
        }
    }
    assert!(game.message().contains("Dawn"), "{}", game.message());
    assert!(LAMPS.iter().all(|lamp| game.brightness(lamp) > 0.0));
    assert!(game.glooms().is_empty());

    game.walk(0.0, 0.0);
    game.hold("light", false);
    game.run(6.0);
    assert!(game.is_playing_night(2), "{}", game.screen());
    assert!(LAMPS.iter().all(|lamp| game.brightness(lamp) == 0.0));
    assert!(game.glooms().len() > first_night);
    let second_speed = game.fastest_hunting_gloom(2.0);
    assert!(
        second_speed > first_speed + 0.1,
        "{first_speed} then {second_speed}"
    );
}

#[test]
fn a_lamp_burns_for_less_time_on_a_later_night() {
    let mut game = Game::start_without_glooms();
    let first_night = game.dimming_of_a_new_flame("Lamp2");
    game.walk_to("Hearth", 2.0);
    for lamp in LAMPS.into_iter().filter(|lamp| *lamp != "Lamp2") {
        game.light(lamp);
        game.walk_to("Hearth", 2.0);
        game.run(2.0);
    }
    game.run(6.0);
    assert!(game.is_playing_night(2), "{}", game.screen());
    let second_night = game.dimming_of_a_new_flame("Lamp2");
    assert!(
        second_night > first_night * 1.01,
        "{first_night} then {second_night}"
    );
}

#[test]
fn a_loss_starts_the_night_again_from_the_beginning() {
    let mut game = Game::start();
    let start = game.position("Warden");
    let homes = game.glooms();
    game.light("Lamp2");
    game.walk_to("Lamp1", 3.0);
    for _ in 0..60 * 60 {
        game.run(FRAME);
        if game.message().contains("went out") {
            break;
        }
    }
    assert!(game.message().contains("went out"), "{}", game.message());
    assert!(
        game.brightness("Lamp2") > 0.0,
        "the lamp went out before the loss"
    );

    game.start_again();
    assert!(game.is_playing_night(1), "{}", game.screen());
    assert!(game.brightness("Lamp2") == 0.0, "a lamp still burns");
    assert!(
        game.position("Warden").distance(start) < 0.5,
        "the warden did not go back"
    );
    let glooms = game.glooms();
    assert_eq!(glooms.len(), homes.len());
    for gloom in glooms {
        let at_a_gate = homes.iter().any(|home| home.distance(gloom) < 1.0);
        assert!(at_a_gate, "a gloom at {gloom} did not go back to a gate");
    }
    assert!(game.oil() > 0.95);
}

#[test]
fn the_warden_can_refill_a_burning_lamp() {
    let mut game = Game::start_without_glooms();
    game.light("Lamp2");
    // A lamp can take oil again when it has less than 90% of its time left.
    game.run(8.0);
    let dimmer = game.brightness("Lamp2");
    game.hold("light", true);
    game.run(1.5);
    game.hold("light", false);
    assert!(
        game.brightness("Lamp2") > dimmer + 0.5,
        "the lamp did not take more oil"
    );
}

#[test]
fn losing_a_later_night_starts_that_night_again() {
    let mut game = Game::start_without_glooms();
    game.light_every_lamp();
    game.run(6.0);
    assert!(game.is_playing_night(2), "{}", game.screen());

    game.walk_to("Lamp2", 3.0);
    game.run(45.0);
    assert!(game.message().contains("went out"), "{}", game.message());
    game.start_again();
    assert!(game.is_playing_night(2), "{}", game.screen());
    assert!(game.oil() > 0.95);
}

#[test]
fn dawn_needs_all_five_lamps_to_burn_at_the_same_time() {
    let mut game = Game::start_with(|app| {
        set_property(app, "Night", "glooms", 0.into());
        set_property(app, "Night", "extraGloomsEachNight", 0.into());
        set_property(app, "Night", "burnSeconds", 5.into());
    });
    for lamp in LAMPS {
        game.light(lamp);
        assert!(game.brightness(lamp) > 0.0, "{lamp} did not light");
        assert!(!game.message().contains("Dawn"), "dawn came after {lamp}");
        game.walk_to("Hearth", 2.0);
    }
    game.run(1.0);
    assert!(LAMPS.iter().any(|lamp| game.brightness(lamp) == 0.0));
    assert!(game.is_playing_night(1), "{}", game.screen());
}

/// Keeps the warden just inside the safe light, on the side of `toward`, for 15 seconds. Fails if
/// a Gloom takes oil there, or if no Gloom comes within reach.
fn check_safe_light(game: &mut Game, light: &str, safe_radius: f32, toward: &str) {
    const REACH: f32 = 1.0;
    let center = game.position(light);
    let direction = (game.position(toward) - center).with_y(0.0).normalize();
    let spot = center + direction * (safe_radius - 0.15);
    let mut frames_in_reach_of_a_gloom = 0;
    for _ in 0..900 {
        // Go back to the spot after each push.
        let offset = (spot - game.position("Warden")).with_y(0.0);
        let step = if offset.length() > 0.05 {
            offset.normalize()
        } else {
            Vec3::ZERO
        };
        game.walk(step.x, step.z);
        let warden = game.position("Warden");
        let is_safe =
            Vec2::new(warden.x - center.x, warden.z - center.z).length() < safe_radius - 0.05;
        let before = game.oil();
        game.run(FRAME);
        if is_safe {
            assert!(
                before - game.oil() < 0.05,
                "a gloom took oil in the safe light of {light}"
            );
            if game.nearest_gloom_to("Warden") < REACH {
                frames_in_reach_of_a_gloom += 1;
            }
        }
    }
    assert!(
        frames_in_reach_of_a_gloom > 0,
        "no gloom came within reach of the safe warden"
    );
}

#[test]
fn a_gloom_cannot_take_oil_from_a_warden_in_the_safe_light() {
    let mut game = Game::start();
    game.run(0.1);
    // The Glooms cannot see the hearth from their gates, so the warden must lead them to it.
    game.walk_to("Lamp2", 6.0);
    check_safe_light(&mut game, "Hearth", 3.6, "Lamp2");
}

#[test]
fn a_gloom_cannot_take_oil_from_a_warden_in_the_safe_light_of_a_lamp() {
    let mut game = Game::start();
    game.run(0.1);
    game.light("Lamp2");
    check_safe_light(&mut game, "Lamp2", 3.8, "Hearth");
    assert!(game.brightness("Lamp2") > 0.0);
}

#[test]
fn a_careful_player_can_win_all_three_nights_and_play_again() {
    let mut game = Game::start();
    let mut is_refilling = false;
    let mut has_played_night_3 = false;
    let mut glooms_each_night = vec![game.glooms().len()];
    for _ in 0..60 * 420 {
        game.play_a_frame(&mut is_refilling);
        assert!(!game.message().contains("went out"), "the player lost");
        let night = glooms_each_night.len() + 1;
        if game.is_playing_night(night) {
            game.run(FRAME);
            glooms_each_night.push(game.glooms().len());
        }
        has_played_night_3 |= game.screen().shows("Night 3 of 3");
        if game.message().contains("You kept the light") {
            break;
        }
    }
    assert!(
        game.message().contains("You kept the light"),
        "{}",
        game.message()
    );
    assert!(has_played_night_3, "the player won before night 3");
    assert_eq!(glooms_each_night, [3, 4, 5]);

    game.start_again();
    assert!(game.is_playing_night(1), "{}", game.screen());
}

#[test]
fn a_round_object_does_not_have_square_corners() {
    // The diagonal path is clear of the round hearth, but a square corner would block it.
    const CLEAR_OF_CIRCLE: f32 = 0.9 + 0.45;
    let diagonal = Vec2::new(1.0, 1.0).normalize();
    let mut game = Game::start_without_glooms();
    game.walk_to_point(Vec3::new(-0.71, 0.0, 2.83), 0.05);

    let distance_from_path = |game: &Game| {
        let offset = game.position("Warden") - game.position("Hearth");
        Vec2::new(offset.x, offset.z).dot(diagonal)
    };
    let start = distance_from_path(&game);
    assert!(
        (CLEAR_OF_CIRCLE..1.65).contains(&start),
        "the path starts at {start}"
    );

    game.walk(diagonal.x, -diagonal.y);
    for _ in 0..72 {
        game.run(FRAME);
        let moved = (distance_from_path(&game) - start).abs();
        assert!(moved < 0.03, "a corner moved the warden by {moved}");
    }
}

#[test]
fn the_camera_follows_the_warden() {
    let mut game = Game::start_without_glooms();
    let target_x = |game: &Game| {
        let camera = game.app.world.get_resource::<Camera3D>().unwrap();
        camera.target.x
    };
    let start = target_x(&game);

    game.walk(1.0, 0.0);
    game.run(1.5);
    assert!(target_x(&game) > start + 1.0);
}

fn project_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden")
}

/// Returns the input of the game after the change, with the names of its actions and axes.
fn input_with(change: impl FnOnce(&mut InputState)) -> (InputState, Vec<String>, Vec<String>) {
    let map = LoadedProject::load(project_dir()).unwrap().manifest.input;
    let mut actions: Vec<String> = map.actions.keys().cloned().collect();
    let mut axes: Vec<String> = map.axes.keys().cloned().collect();
    actions.sort();
    axes.sort();
    let mut input = InputState::with_map(map);
    change(&mut input);
    input.evaluate_frame();
    (input, actions, axes)
}

/// Returns the value of each axis in the controls of the game.
fn axes_with(change: impl FnOnce(&mut InputState)) -> Vec<(String, f32)> {
    let (input, _, axes) = input_with(change);
    axes.into_iter()
        .map(|name| (name.clone(), input.axis(&name)))
        .collect()
}

/// Returns the state of each action in the controls of the game.
fn actions_with(change: impl FnOnce(&mut InputState)) -> Vec<(String, bool)> {
    let (input, actions, _) = input_with(change);
    actions
        .into_iter()
        .map(|name| (name.clone(), input.is_action_pressed(&name)))
        .collect()
}

fn button(button: GamepadButton) -> impl FnOnce(&mut InputState) {
    move |input| input.set_gamepad_state(HashSet::from([button]), HashMap::new())
}

fn stick(axis: GamepadAxis, value: f32) -> impl FnOnce(&mut InputState) {
    move |input| input.set_gamepad_state(HashSet::new(), HashMap::from([(axis, value)]))
}

fn key(key: KeyCode) -> impl FnOnce(&mut InputState) {
    move |input| input.set_key(key, true)
}

#[test]
fn the_down_key_moves_the_warden_down_the_screen() {
    let mut game = Game::start_without_glooms();
    let start = game.position("Warden");
    game.input().set_key(KeyCode::S, true);
    game.run(0.5);
    assert!(game.position("Warden").z > start.z + 1.0);
}

#[test]
fn a_gamepad_stick_moves_the_warden_like_the_keys() {
    // gilrs gives a positive Y value when the player pushes the stick up.
    assert_eq!(
        axes_with(stick(GamepadAxis::LeftStickY, 1.0)),
        axes_with(key(KeyCode::W))
    );
    assert_eq!(
        axes_with(stick(GamepadAxis::LeftStickX, 1.0)),
        axes_with(key(KeyCode::D))
    );
}

#[test]
fn the_gamepad_buttons_do_what_the_messages_say() {
    assert_eq!(
        actions_with(button(GamepadButton::South)),
        actions_with(key(KeyCode::Space))
    );
    assert_eq!(
        actions_with(button(GamepadButton::East)),
        actions_with(key(KeyCode::Shift))
    );
}

#[test]
fn the_screen_shows_the_oil_the_lamps_and_the_night() {
    let mut game = Game::start_without_glooms();
    let screen = game.screen();
    for part in ["Oil", "0 of 5 lamps", "Night 1 of 3"] {
        assert!(screen.shows(part), "no {part:?} in {screen}");
    }
    assert!(game.oil() > 0.95, "{screen}");
    assert_eq!(screen.icons.len(), 5, "one icon for each lamp");
    assert!(game.message().is_empty(), "{}", game.message());

    game.light("Lamp2");
    let lit = game.screen();
    assert!(lit.shows("1 of 5 lamps"), "{lit}");
    let changed = lit
        .icons
        .iter()
        .zip(&screen.icons)
        .filter(|(now, before)| now != before)
        .count();
    assert_eq!(changed, 1, "the icon of the lit lamp changes");
}
