#[cfg(test)]
mod tests {
    use phi_core::{PauseReason, Time, World};
    use phi_input::{InputState, KeyCode, MouseButton};

    use super::FocusPause;

    fn world() -> World {
        let mut world = World::new();
        world.insert_resource(Time::default());
        world.insert_resource(InputState::default());
        world
    }

    fn paused(world: &World) -> Option<PauseReason> {
        world.get_resource::<Time>().unwrap().paused
    }

    fn set_paused(world: &mut World, paused: Option<PauseReason>) {
        world.get_resource_mut::<Time>().unwrap().paused = paused;
    }

    #[test]
    fn a_lost_focus_releases_the_keys_and_buttons_and_pauses_for_focus() {
        let mut world = world();
        let input = world.get_resource_mut::<InputState>().unwrap();
        input.set_key(KeyCode::D, true);
        input.set_mouse_button(MouseButton::Left, true);
        let mut focus = FocusPause::default();

        focus.set_focused(&mut world, false);

        let input = world.get_resource::<InputState>().unwrap();
        assert!(!input.is_key_down(KeyCode::D));
        assert!(!input.is_mouse_down(MouseButton::Left));
        assert_eq!(paused(&world), Some(PauseReason::Focus));
    }

    #[test]
    fn the_focus_resumes_a_focus_pause() {
        let mut world = world();
        let mut focus = FocusPause::default();
        focus.set_focused(&mut world, false);

        focus.set_focused(&mut world, true);

        assert_eq!(paused(&world), None);
    }

    #[test]
    fn a_hidden_window_pauses_until_it_is_visible_and_has_the_focus() {
        let mut world = world();
        let mut focus = FocusPause::default();

        focus.set_visible(&mut world, false);
        assert_eq!(paused(&world), Some(PauseReason::Focus));
        focus.set_focused(&mut world, false);
        focus.set_visible(&mut world, true);
        assert_eq!(paused(&world), Some(PauseReason::Focus));
        focus.set_focused(&mut world, true);

        assert_eq!(paused(&world), None);
    }

    #[test]
    fn a_lost_focus_keeps_the_reason_of_a_game_pause() {
        let mut world = world();
        set_paused(&mut world, Some(PauseReason::Game));
        let mut focus = FocusPause::default();

        focus.set_focused(&mut world, false);

        assert_eq!(paused(&world), Some(PauseReason::Game));
    }

    #[test]
    fn the_focus_does_not_resume_a_game_pause() {
        let mut world = world();
        set_paused(&mut world, Some(PauseReason::Game));
        let mut focus = FocusPause::default();
        focus.set_focused(&mut world, false);

        focus.set_focused(&mut world, true);

        assert_eq!(paused(&world), Some(PauseReason::Game));
    }

    #[test]
    fn a_game_pause_during_a_focus_pause_stays_after_the_focus_comes_back() {
        let mut world = world();
        let mut focus = FocusPause::default();
        focus.set_focused(&mut world, false);
        set_paused(&mut world, Some(PauseReason::Game));

        focus.set_focused(&mut world, true);

        assert_eq!(paused(&world), Some(PauseReason::Game));
    }
}
