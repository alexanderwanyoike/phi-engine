//! The drawn picture between two fixed steps, where physics shows a blend of the last two poses.

use phi_core::Vec3;
use phi_scene::{Camera3D, GlobalTransform3D};

use crate::game::{Game, FRAME};
use crate::project::set_property;

const TOLERANCE: f32 = 1e-4;

fn drawn_position(game: &Game, name: &str) -> Vec3 {
    game.app
        .world
        .get_component::<GlobalTransform3D>(game.entity(name))
        .unwrap()
        .0
        .translation
        .into()
}

#[test]
fn the_camera_looks_at_the_drawn_warden_between_two_steps() {
    let mut game = Game::start_with(|app| {
        set_property(app, "Night", "glooms", 0.into());
        set_property(app, "Night", "extraGloomsEachNight", 0.into());
        // With no delay, the camera target is the place of the warden in each frame.
        set_property(app, "FollowCamera", "follow", 1.into());
        set_property(app, "FollowCamera", "response", 100_000.into());
    });
    game.draw_between_steps();

    for (x, z) in [(1.0, 0.0), (-0.5, 1.0), (0.0, 0.0)] {
        game.walk(x, z);
        for frame in 0..30 {
            game.run(FRAME);
            let warden = drawn_position(&game, "Warden");
            let target = game.app.world.get_resource::<Camera3D>().unwrap().target;
            assert!(
                target.distance(Vec3::new(warden.x, 0.0, warden.z)) < TOLERANCE,
                "in frame {frame} of the walk to ({x}, {z}) the camera looks at {target}, \
                 and the warden is drawn at {warden}"
            );
        }
    }
}

#[test]
fn a_new_night_draws_the_warden_at_its_start_with_no_sweep() {
    let mut game = Game::start_with(|app| set_property(app, "Lantern", "oilPerSecond", 40.into()));
    let start = game.position("Warden");
    game.draw_between_steps();
    // The hearth refills the lantern, so the warden walks away from it.
    game.walk_to("Lamp2", 3.0);
    game.run(4.0);
    assert!(game.message().contains("went out"), "{}", game.message());

    game.start_again();
    for frame in 0..5 {
        let drawn = drawn_position(&game, "Warden");
        assert!(
            drawn.distance(start) < TOLERANCE,
            "frame {frame} of the new night draws the warden at {drawn}, not at {start}"
        );
        game.run(FRAME);
    }
}
