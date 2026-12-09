use std::collections::BTreeMap;

use phi_asset::{sync_loading_pause, AssetServer};
use phi_core::{App, PauseReason, Time, Vec2};
use phi_input::InputState;
use serde::{Deserialize, Deserializer, Serialize};

/// The synthetic input of one fixed update of a replay. The desktop and a browser step a
/// replay with this one function, so that both give the game the same input.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ReplayInput {
    #[serde(default)]
    pub axes: BTreeMap<String, f32>,
    #[serde(default)]
    pub actions: BTreeMap<String, bool>,
    /// Mouse movement in pixels, with +y down. It counts once in this frame and fixed step.
    #[serde(
        default,
        skip_serializing_if = "mouse_delta_is_zero",
        deserialize_with = "deserialize_mouse_delta"
    )]
    pub mouse_delta: [f32; 2],
}

fn mouse_delta_is_zero(delta: &[f32; 2]) -> bool {
    *delta == [0.0, 0.0]
}

fn deserialize_mouse_delta<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<[f32; 2], D::Error> {
    let delta = <[f32; 2]>::deserialize(deserializer)?;
    if !Vec2::from_array(delta).is_finite() {
        return Err(serde::de::Error::custom(
            "mouse_delta must contain two finite numbers",
        ));
    }
    Ok(delta)
}

/// A loading wait does not consume the recorded input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum ReplayStep {
    Complete,
    WaitingForAssets,
}

impl ReplayInput {
    /// Applies the record only when no held load prevents its fixed update.
    pub fn try_step_fixed(&self, app: &mut App) -> ReplayStep {
        if let Some(server) = app.world.get_resource_mut::<AssetServer>() {
            if server.is_holding() {
                server.poll();
                if server.is_holding() {
                    return ReplayStep::WaitingForAssets;
                }
            }
            sync_loading_pause(&mut app.world);
        }
        let input = app
            .world
            .get_resource_mut::<InputState>()
            .expect("a replay steps an app with the InputPlugin");
        let before_step = input.step();
        input.clear_synthetic();
        for (name, &value) in &self.axes {
            input.set_synthetic_axis(name.as_str(), value);
        }
        for (name, &pressed) in &self.actions {
            input.set_synthetic_action(name.as_str(), pressed);
        }
        input.add_synthetic_mouse_motion(Vec2::from_array(self.mouse_delta));
        let time = app.world.resource_or_default::<Time>();
        let before_pause = time.paused;
        let fixed_dt = time.fixed_dt;
        app.tick(fixed_dt);
        let after_step = app
            .world
            .get_resource::<InputState>()
            .expect("a replay keeps the InputPlugin resource")
            .step();
        let loading = app
            .world
            .get_resource::<Time>()
            .is_some_and(|time| time.paused == Some(PauseReason::Loading));
        if after_step == before_step && loading && before_pause.is_none() {
            ReplayStep::WaitingForAssets
        } else {
            ReplayStep::Complete
        }
    }

    /// Waits on the desktop without using an input record for the waiting frames.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn step_fixed(&self, app: &mut App) -> Result<(), phi_asset::WaitError> {
        loop {
            if self.try_step_fixed(app) == ReplayStep::Complete {
                return Ok(());
            }
            app.world
                .get_resource_mut::<AssetServer>()
                .expect("a replay waits only for a held asset load")
                .complete_held()?;
        }
    }
}

#[cfg(test)]
mod tests {
    use phi_core::{App, Stage, Vec2};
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
            ..Default::default()
        }
    }

    #[test]
    fn a_step_runs_one_fixed_update_with_the_input() {
        let mut app = app();

        lit_and_moving().step_fixed(&mut app).unwrap().unwrap();

        assert_eq!(app.world.get_resource::<Seen>().unwrap(), &[(0.5, true)]);
    }

    #[test]
    fn a_step_releases_the_input_that_it_does_not_give() {
        let mut app = app();

        lit_and_moving().step_fixed(&mut app).unwrap().unwrap();
        ReplayInput::default()
            .step_fixed(&mut app)
            .unwrap()
            .unwrap();

        assert_eq!(
            app.world.get_resource::<Seen>().unwrap(),
            &[(0.5, true), (0.0, false)]
        );
    }

    #[test]
    fn a_replay_gives_mouse_movement_once_to_both_phases() {
        let mut app = app();
        let input: ReplayInput =
            serde_json::from_value(serde_json::json!({"mouse_delta":[12.0,-3.0]})).unwrap();
        input.step_fixed(&mut app).unwrap();
        let state = app.world.get_resource::<InputState>().unwrap();
        assert_eq!(state.mouse_delta(), Vec2::new(12.0, -3.0));
        assert_eq!(state.step_mouse_delta(), Vec2::new(12.0, -3.0));
        assert_eq!(
            serde_json::to_value(&input).unwrap()["mouse_delta"],
            serde_json::json!([12.0, -3.0])
        );

        ReplayInput::default().step_fixed(&mut app).unwrap();
        let state = app.world.get_resource::<InputState>().unwrap();
        assert_eq!(state.mouse_delta(), Vec2::ZERO);
        assert_eq!(state.step_mouse_delta(), Vec2::ZERO);
    }

    #[test]
    fn a_replay_with_zero_mouse_movement_keeps_the_old_record_format() {
        let old = serde_json::json!({"axes": {}, "actions": {}});
        let input: ReplayInput = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(input, ReplayInput::default());
        assert_eq!(serde_json::to_value(input).unwrap(), old);
    }

    #[test]
    fn replay_mouse_movement_must_be_finite() {
        assert!(serde_json::from_str::<ReplayInput>(r#"{"mouse_delta":[1e100,0]}"#).is_err());
        assert!(serde_json::from_value::<ReplayInput>(
            serde_json::json!({"mouse_delta":[1e100,0]})
        )
        .is_err());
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

        lit_and_moving().step_fixed(&mut app).unwrap().unwrap();
        ReplayInput::default()
            .step_fixed(&mut app)
            .unwrap()
            .unwrap();
        assert_eq!(
            app.world.get_resource::<Seen>().unwrap(),
            &[(0.5, true), (0.0, false)]
        );
    }

    #[test]
    #[should_panic(expected = "InputPlugin")]
    fn a_step_needs_the_input_of_the_app() {
        lit_and_moving()
            .step_fixed(&mut App::new())
            .unwrap()
            .unwrap();
    }
}
