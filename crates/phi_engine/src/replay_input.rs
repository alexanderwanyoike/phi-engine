use std::collections::BTreeMap;

use phi_core::{App, Time};
use phi_input::InputState;
use serde::{Deserialize, Serialize};

/// The synthetic input of one fixed update of a replay. The desktop and a browser step a
/// replay with this one function, so that both give the game the same input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReplayInput {
    #[serde(default)]
    pub axes: BTreeMap<String, f32>,
    #[serde(default)]
    pub actions: BTreeMap<String, bool>,
}

impl ReplayInput {
    /// Gives the app only this synthetic input, and advances it by one frame of `fixed_dt`. In
    /// a game that only these steps advance, each step is one fixed update, except in a pause.
    pub fn step_fixed(&self, app: &mut App) {
        let input = app
            .world
            .get_resource_mut::<InputState>()
            .expect("a replay steps an app with the InputPlugin");
        input.clear_synthetic();
        for (name, &value) in &self.axes {
            input.set_synthetic_axis(name.as_str(), value);
        }
        for (name, &pressed) in &self.actions {
            input.set_synthetic_action(name.as_str(), pressed);
        }
        let fixed_dt = app.world.resource_or_default::<Time>().fixed_dt;
        app.tick(fixed_dt);
    }
}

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

    #[test]
    fn a_held_load_does_not_consume_the_first_replay_input() {
        use phi_asset::{
            AssetError, AssetLoader, AssetPath, AssetPlugin, AssetServer, DependencyBytes,
            LoadContext, MemoryReader,
        };

        struct Loader;
        impl AssetLoader for Loader {
            fn extensions(&self) -> &'static [&'static str] {
                &["png"]
            }
            fn dependencies(&self, _: &[u8], _: &AssetPath) -> Result<Vec<AssetPath>, AssetError> {
                Ok(vec![AssetPath::new("assets/images/fixture.bin").unwrap()])
            }
            fn load(
                &self,
                _: &[u8],
                _: &DependencyBytes,
                context: &mut LoadContext,
            ) -> Result<(), AssetError> {
                context.set_asset(());
                Ok(())
            }
        }

        let reader = MemoryReader::default();
        reader.insert("assets/images/fixture.png", vec![1]).unwrap();
        reader.insert("assets/images/fixture.bin", vec![2]).unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(Loader);
        server.hold([AssetPath::new("assets/images/fixture.png").unwrap()]);
        let mut app = app();
        app.insert_resource(server).add_plugin(AssetPlugin);

        lit_and_moving().step_fixed(&mut app);
        ReplayInput::default().step_fixed(&mut app);
        assert_eq!(
            app.world.get_resource::<Seen>().unwrap(),
            &[(0.5, true), (0.0, false)]
        );
    }

    #[test]
    #[should_panic(expected = "InputPlugin")]
    fn a_step_needs_the_input_of_the_app() {
        lit_and_moving().step_fixed(&mut App::new());
    }
}
