use phi_animation::write_poses;
use phi_core::Vec3;
use phi_scene::PlayAnimationArgs;

use super::support::{assert_position, Fixture};

fn hold_move(fixture: &mut Fixture) {
    fixture
        .play(PlayAnimationArgs {
            time: Some(1.0),
            speed: 0.0,
            ..fixture.args("Move")
        })
        .unwrap();
    write_poses(&mut fixture.app.world).unwrap();
}

#[test]
fn two_clip_weights_follow_the_hand_values_over_a_point_two_second_fade() {
    let mut fixture = Fixture::new();
    hold_move(&mut fixture);
    fixture
        .play(PlayAnimationArgs {
            crossfade: 0.2,
            speed: 0.0,
            ..fixture.args("Still")
        })
        .unwrap();
    write_poses(&mut fixture.app.world).unwrap();
    assert_position(fixture.pose().position, Vec3::new(2.0, 1.0, 0.0));
    for step in 1..=12 {
        fixture.app.tick(1.0 / 60.0);
        let old_weight = 1.0 - step as f32 / 12.0;
        assert_position(
            fixture.pose().position,
            Vec3::new(2.0 * old_weight, 1.0, 0.0),
        );
    }
    assert_position(fixture.pose().position, Vec3::Y);
}
