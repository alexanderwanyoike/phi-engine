use phi_core::World;
use phi_script::QuitControl;

use crate::host_request::HostRequest;

/// What the window host must do after a frame of the game. The host never changes the window
/// title during a game, because the interface shows the state of the game.
pub(crate) fn after_frame(world: &World) -> Option<HostRequest> {
    world
        .get_resource::<QuitControl>()
        .is_some_and(QuitControl::is_requested)
        .then_some(HostRequest::Exit)
}

#[cfg(test)]
mod tests {
    use phi_core::World;
    use phi_scene::HudOverlay;
    use phi_script::QuitControl;

    use super::after_frame;
    use crate::host_request::HostRequest;

    #[test]
    fn the_host_does_not_change_the_window_title_during_a_game() {
        let mut world = World::new();
        world.insert_resource(HudOverlay {
            status_title: "Night 1 of 3".to_owned(),
            ..HudOverlay::default()
        });
        assert_eq!(after_frame(&world), None);
    }

    #[test]
    fn a_quit_request_of_the_scripts_closes_the_window() {
        let mut world = World::new();
        world.insert_resource(QuitControl::allowed());
        assert_eq!(after_frame(&world), None);

        world.get_resource_mut::<QuitControl>().unwrap().request();
        assert_eq!(after_frame(&world), Some(HostRequest::Exit));
    }
}
