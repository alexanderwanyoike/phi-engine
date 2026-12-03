use phi_core::World;
use phi_script::QuitControl;

/// The scripts asked to close the game, so the window host closes its window after the frame.
pub(crate) fn quit_requested(world: &World) -> bool {
    world
        .get_resource::<QuitControl>()
        .is_some_and(QuitControl::is_requested)
}

#[cfg(test)]
mod tests {
    use phi_core::World;
    use phi_script::QuitControl;

    use super::quit_requested;

    #[test]
    fn a_quit_request_of_the_scripts_closes_the_window() {
        let mut world = World::new();
        world.insert_resource(QuitControl::allowed());
        assert!(!quit_requested(&world));

        world.get_resource_mut::<QuitControl>().unwrap().request();
        assert!(quit_requested(&world));
    }
}
