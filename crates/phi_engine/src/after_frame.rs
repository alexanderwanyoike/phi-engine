use phi_core::World;
use phi_scene::HudOverlay;

use crate::host_request::HostRequest;

/// What the window host must do after a frame of the game.
pub(crate) fn after_frame(world: &World) -> Option<HostRequest> {
    let hud = world.get_resource::<HudOverlay>()?;
    (!hud.status_title.is_empty()).then(|| HostRequest::SetTitle(hud.status_title.clone()))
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
