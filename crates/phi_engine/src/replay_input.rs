#[cfg(test)]
mod tests {
    use phi_core::{App, Stage};
    use phi_input::{InputMap, InputPlugin, InputState};

    use super::ReplayInput;

    /// The `move_x` axis and the `light` action in each fixed update of the app.
    type Seen = Vec<(f32, bool)>;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugin(InputPlugin::with_map(InputMap::default()))
            .insert_resource(Seen::new())
            .add_system(Stage::FixedUpdate, |world| {
                let input = world.get_resource::<InputState>().unwrap();
                let seen = (input.axis("move_x"), input.is_action_pressed("light"));
                world.get_resource_mut::<Seen>().unwrap().push(seen);
            });
        app
    }

    fn lit_and_moving() -> ReplayInput {
        ReplayInput {
            axes: [("move_x".to_owned(), 0.5)].into(),
            actions: [("light".to_owned(), true)].into(),
        }
    }

    #[test]
    fn a_step_runs_one_fixed_update_with_the_input() {
        let mut app = app();

        lit_and_moving().step_fixed(&mut app);

        assert_eq!(app.world.get_resource::<Seen>().unwrap(), &[(0.5, true)]);
    }

    #[test]
    fn a_step_releases_the_input_that_it_does_not_give() {
        let mut app = app();

        lit_and_moving().step_fixed(&mut app);
        ReplayInput::default().step_fixed(&mut app);

        assert_eq!(
            app.world.get_resource::<Seen>().unwrap(),
            &[(0.5, true), (0.0, false)]
        );
    }
}
