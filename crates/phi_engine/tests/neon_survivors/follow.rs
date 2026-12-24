//! The player, the shield and the camera move in each frame, and a new bolt starts at the shown
//! player, also when a frame is shorter than a fixed step.

use std::collections::HashSet;

use phi_core::{App, Entity, Name, Stage, Tag, Time, Transform2D, Vec2, World};
use phi_engine::scene::{Camera2D, InterpolatedPose2D};
use phi_input::InputState;

use crate::{
    assert_no_script_error, build, entity_named, set_player, wait_for_loads, FRAME, STRONG,
};

/// Two frames for each fixed step, as on a display at 120 Hz.
const SHORT_FRAME: f32 = FRAME / 2.0;

/// The frames of the check. The player moves right for this time, and does not get to the wall.
const CHECKED_FRAMES: u32 = 90;

/// The game with a player whose shield is never empty, who holds a move to the right, after
/// its first fixed step.
fn start_moving_right() -> App {
    let mut app = build();
    set_player(&mut app, STRONG);
    app.startup();
    let mut app = wait_for_loads(app);
    let input = app.world.get_resource_mut::<InputState>().unwrap();
    input.set_synthetic_axis("move_x", 1.0);
    // The player starts to move in the first fixed step.
    app.step_frames(2, SHORT_FRAME);
    app
}

/// The position of the player in the picture of this frame.
fn shown_player(app: &App) -> Vec2 {
    let player = entity_named(app, "Player");
    let local = *app.world.get_component::<Transform2D>(player).unwrap();
    let pose = app
        .world
        .get_component::<InterpolatedPose2D>(player)
        .expect("the player body has an interpolated pose");
    let fraction = app.world.get_resource::<Time>().unwrap().fixed_fraction();
    pose.transform(fraction, local).position
}

fn player_rotation(app: &App) -> f32 {
    let player = entity_named(app, "Player");
    app.world
        .get_component::<Transform2D>(player)
        .unwrap()
        .rotation
}

fn shield(app: &App) -> Vec2 {
    let shield = entity_named(app, "PlayerShieldRing");
    app.world
        .get_component::<Transform2D>(shield)
        .unwrap()
        .position
}

fn camera(app: &App) -> Vec2 {
    app.world.get_resource::<Camera2D>().unwrap().position
}

/// Moves each enemy far from the player before the scripts run, so that no hit shakes the camera.
fn keep_the_enemies_away(world: &mut World) {
    let enemies: Vec<Entity> = world
        .query::<Name>()
        .into_iter()
        .filter(|(_, name)| ["NeonSwarmer", "NeonTank"].contains(&name.0.as_str()))
        .map(|(entity, _)| entity)
        .collect();
    for enemy in enemies {
        world
            .get_component_mut::<Transform2D>(enemy)
            .unwrap()
            .position = Vec2::splat(100.0);
    }
}

#[test]
fn the_shown_player_moves_in_each_short_frame_also_when_it_turns() {
    let mut app = start_moving_right();
    let mut last = shown_player(&app);
    let mut turns = 0;
    let mut last_rotation = player_rotation(&app);

    for frame in 0..CHECKED_FRAMES {
        app.step_frames(1, SHORT_FRAME);
        let shown = shown_player(&app);
        assert!(
            shown.x - last.x > 0.02,
            "in frame {frame}, the shown player moved from {last} to {shown}"
        );
        last = shown;
        let rotation = player_rotation(&app);
        if rotation != last_rotation {
            turns += 1;
        }
        last_rotation = rotation;
    }
    assert_no_script_error(&app);
    assert!(turns > 10, "the player turned in only {turns} frames");
}

#[test]
fn the_shield_is_on_the_shown_player_in_each_frame() {
    let mut app = start_moving_right();

    for frame in 0..CHECKED_FRAMES {
        app.step_frames(1, SHORT_FRAME);
        let (shield, player) = (shield(&app), shown_player(&app));
        assert!(
            shield.distance(player) < 1e-4,
            "in frame {frame}, the shield is at {shield} and the player at {player}"
        );
    }
    assert_no_script_error(&app);
}

#[test]
fn the_camera_moves_by_almost_the_same_distance_in_each_frame() {
    let mut app = start_moving_right();
    app.add_system(Stage::PreUpdate, keep_the_enemies_away);
    let mut moves = Vec::new();
    let mut last = camera(&app);

    for _ in 0..CHECKED_FRAMES {
        app.step_frames(1, SHORT_FRAME);
        let next = camera(&app);
        moves.push(next.x - last.x);
        last = next;
    }

    assert_no_script_error(&app);
    // The camera eases to the player, so the moves grow in the first frames.
    for (frame, pair) in moves.windows(2).enumerate().skip(30) {
        let ratio = pair[1] / pair[0];
        assert!(
            (0.95..1.05).contains(&ratio),
            "in frame {frame}, the camera moved {} and then {}",
            pair[0],
            pair[1]
        );
    }
}

fn bolts(app: &App) -> HashSet<Entity> {
    app.world
        .query::<Tag>()
        .into_iter()
        .filter(|(_, tag)| tag.0 == "projectile")
        .map(|(entity, _)| entity)
        .collect()
}

#[test]
fn a_new_bolt_starts_in_front_of_the_shown_player() {
    let mut app = start_moving_right();
    let mut old = bolts(&app);
    let mut checked = 0;

    for _ in 0..CHECKED_FRAMES {
        app.step_frames(1, SHORT_FRAME);
        let now = bolts(&app);
        for &bolt in now.difference(&old) {
            let start = app
                .world
                .get_component::<Transform2D>(bolt)
                .unwrap()
                .position;
            let player = shown_player(&app);
            let gap = start.distance(player);
            assert!(
                (gap - 0.85).abs() < 1e-3,
                "a bolt starts {gap} from the shown player"
            );
            checked += 1;
        }
        old = now;
    }

    assert_no_script_error(&app);
    assert!(checked >= 3, "only {checked} bolts");
}
