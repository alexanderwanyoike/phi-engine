//! Plays Lampwarden without a window, through the actions and axes in its `phi.toml`.

#[cfg(feature = "live_tools")]
mod agent;
mod audio;
mod colliders;
mod display;
mod drawn;
mod game;
mod hud;
mod journey;
mod obstacles;
mod parts;
mod pause;
mod project;
mod replay;
mod screens;
mod settings;
#[path = "../support/mod.rs"]
mod support;
mod title;
mod vibration;

use std::collections::{HashMap, HashSet};

use phi_core::{Name, Transform3D, Vec2, Vec3};
use phi_engine::LoadedProject;
use phi_input::{GamepadAxis, GamepadButton, InputState, KeyCode};
use phi_scene::{descendants, Camera3D, CharacterBody, NotShadowCaster};

use game::{Device, Game, FRAME, LAMPS, SCENE_CHANGE};
use project::{project_dir, set_property};

/// Physics keeps the warden this far from a surface.
fn safe_margin(game: &Game) -> f32 {
    game.app
        .world
        .get_component::<CharacterBody>(game.entity("Warden"))
        .unwrap()
        .safe_margin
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

/// The base of the hearth is solid, from the first step.
#[test]
fn the_warden_walks_until_the_base_of_the_hearth_stops_it() {
    let mut game = Game::start_without_glooms();
    game.walk(0.0, -1.0);
    game.run(3.0);

    let gap = game.position("Warden").z - game.position("Hearth").z;
    // The base has a radius of 0.9 m, and the warden has a radius of 0.45 m.
    assert!(
        (gap - 1.35 - safe_margin(&game)).abs() < 0.005,
        "the warden stopped {gap} m from the hearth"
    );
}

/// The base of a lamp stops the warden at its stand, not at the world origin.
#[test]
fn the_warden_walks_until_the_base_of_a_lamp_stops_it() {
    let mut game = Game::start_without_glooms();
    // North of the hearth, on the line to the third lamp.
    let warden = game.entity("Warden");
    game.app
        .world
        .get_component_mut::<Transform3D>(warden)
        .unwrap()
        .position
        .z = -4.0;
    game.walk(0.0, -1.0);
    game.run(2.0);

    let gap = game.position("Warden").z - game.position("Lamp3").z;
    // The base has a radius of 0.4 m, and the warden has a radius of 0.45 m.
    assert!(
        (gap - 0.85 - safe_margin(&game)).abs() < 0.005,
        "the warden stopped {gap} m from the lamp"
    );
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

/// The tray and the post are just below the shadowed light of the lamp, so as casters they
/// would put a wide dark disc on the ground under a lit lamp.
#[test]
fn the_tray_and_the_post_of_each_lamp_cast_no_shadow() {
    for (scene, game, lamps) in scenes() {
        for lamp in lamps {
            let stand = format!("LampStand{}", lamp.trim_start_matches("Lamp"));
            for part in ["LampTray", "LampPost"] {
                assert!(
                    !casts_shadow(&game, &stand, part),
                    "{part} of {stand} casts a shadow in {scene}"
                );
            }
        }
    }
}

/// The light of the hearth is 0.5 m above its rim, so as casters the base, the rim and the
/// coals would put a dark band on the ground around the hearth.
#[test]
fn the_base_the_rim_and_the_coals_of_the_hearth_cast_no_shadow() {
    for (scene, game, _) in scenes() {
        for part in ["HearthBase", "HearthRim", "Coals"] {
            assert!(
                !casts_shadow(&game, "Fireplace", part),
                "{part} casts a shadow in {scene}"
            );
        }
    }
}

/// The logs and the flame are just below or around the light of the hearth, so as casters they
/// would put dark spokes on the paving.
#[test]
fn the_logs_and_the_flame_of_the_hearth_cast_no_shadow() {
    for (scene, game, _) in scenes() {
        for part in ["Log1", "Log2", "Log3", "FlameCore"] {
            assert!(
                !casts_shadow(&game, "Fireplace", part),
                "{part} casts a shadow in {scene}"
            );
        }
    }
}

/// The game scene and the title scene, with the lamps that each one shows. The title shows the
/// hearth and the lamp at the house in the same light as the game.
fn scenes() -> [(&'static str, Game, &'static [&'static str]); 2] {
    [
        ("main.scn", Game::start_without_glooms(), &LAMPS),
        ("title.scn", Game::from_title(), &["Lamp3"]),
    ]
}

/// Whether the part of a prefab instance casts a shadow. The parts of each instance have the
/// same names, so the instance root tells them apart.
fn casts_shadow(game: &Game, instance: &str, part: &str) -> bool {
    let world = &game.app.world;
    let entity = descendants(world, game.entity(instance))
        .into_iter()
        .find(|&child| {
            world
                .get_component::<Name>(child)
                .is_some_and(|name| name.0 == part)
        })
        .unwrap_or_else(|| panic!("{instance} has no part named {part}"));
    world.get_component::<NotShadowCaster>(entity).is_none()
}

#[test]
fn a_burning_lamp_shows_sparks_from_its_effect_file() {
    const LAMP_SPARKS: &str = "assets/effects/lamp-sparks.vfx";
    let mut game = Game::start_without_glooms();
    game.run(1.0);
    assert_eq!(
        game.particles("Lamp2"),
        (Some(LAMP_SPARKS.to_owned()), 0),
        "a dark lamp has its sparks effect and no sparks"
    );

    // The rate gives about one spark a frame, so only the burst gives 16 in the first frame.
    game.walk_to("Lamp2", 1.4);
    game.hold("light", true);
    let mut sparks = 0;
    for _ in 0..(1.5 / FRAME) as u32 {
        game.run(FRAME);
        sparks = game.particles("Lamp2").1;
        if sparks > 0 {
            break;
        }
    }
    game.hold("light", false);
    assert!(
        sparks >= 16,
        "the lamp lit with {sparks} sparks, not with a burst of 16"
    );
    game.run(0.5);
    assert!(
        game.particles("Lamp2").1 > 0,
        "the burning lamp has no sparks"
    );

    game.walk_to("Hearth", 2.0);
    game.run(70.0);
    assert_eq!(game.brightness("Lamp2"), 0.0);
    assert_eq!(
        game.particles("Lamp2").1,
        0,
        "the lamp that went out still has sparks"
    );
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
fn an_empty_lantern_ends_the_night_until_the_player_selects_play_again() {
    let mut game = Game::start_without_glooms();
    game.walk_to("Lamp2", 3.0);
    game.hold("light", true);
    game.run(45.0);
    assert!(game.message().contains("went out"), "{}", game.message());
    for button in ["Play again", "Title"] {
        assert!(
            game.button(button).is_some(),
            "no {button:?}: {}",
            game.screen()
        );
    }

    let position = game.position("Warden");
    game.walk(1.0, 0.0);
    game.hold("light", false);
    game.run(1.0);
    game.hold("light", true);
    game.run(1.0);
    assert!(game.position("Warden").distance(position) < 0.01);
    assert!(
        game.message().contains("went out"),
        "only the button starts again: {}",
        game.message()
    );

    game.start_again();
    assert!(game.is_playing_night(1), "{}", game.screen());
    assert!(game.oil() > 0.95);
}

#[test]
fn title_on_a_result_screen_goes_to_the_title_scene() {
    let mut game = Game::start_without_glooms();
    game.walk_to("Lamp2", 3.0);
    game.hold("light", true);
    game.run(45.0);
    assert!(game.message().contains("went out"), "{}", game.message());

    game.press("Title", Device::Mouse);
    game.run(SCENE_CHANGE);

    assert!(game.button("Start").is_some(), "{}", game.screen());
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
    assert!(
        game.message().contains("Dawn"),
        "the dawn waits for the player"
    );
    game.next_night();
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
        if game.message().contains("Dawn") {
            break;
        }
        game.walk_to("Hearth", 2.0);
        game.run(2.0);
    }
    game.next_night();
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
    game.next_night();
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

#[test]
fn the_result_screens_count_the_lamps_and_the_nights_of_the_scene() {
    let mut game = Game::start_with(|app| {
        set_property(app, "Night", "glooms", 0.into());
        set_property(app, "Night", "extraGloomsEachNight", 0.into());
        set_property(app, "Night", "nights", 2.into());
        let lamp = app
            .world
            .query::<Name>()
            .into_iter()
            .find_map(|(entity, name)| (name.0 == "Lamp5").then_some(entity))
            .unwrap();
        app.world.despawn(lamp);
    });
    // The dawn comes after the fourth lamp, which is the last lamp of this scene.
    game.light_every_lamp();
    assert!(
        game.message().contains("All 4 lamps burned until dawn"),
        "{}",
        game.message()
    );

    game.next_night();
    game.light_every_lamp();
    assert!(
        game.message().contains("through all 2 nights"),
        "{}",
        game.message()
    );
}
