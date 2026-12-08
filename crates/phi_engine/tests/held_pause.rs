use phi_asset::{
    AssetError, AssetLoader, AssetPath, AssetPlugin, AssetServer, DependencyBytes, FileReader,
    LoadContext, ReadResult,
};
use phi_core::{App, PauseReason, Stage, Time};
use phi_input::{InputPlugin, InputState};
use phi_ui::UiPlugin;

struct PendingReader;
impl FileReader for PendingReader {
    fn start(&mut self, _: &AssetPath) {}
    fn poll(&mut self) -> Vec<ReadResult> {
        Vec::new()
    }
}

struct TestLoader;
impl AssetLoader for TestLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["png"]
    }
    fn load(&self, _: &[u8], _: &DependencyBytes, _: &mut LoadContext) -> Result<(), AssetError> {
        unreachable!("the reader does not finish")
    }
}

#[test]
fn resuming_a_game_pause_cannot_run_accumulated_steps_during_a_hold() {
    let mut server = AssetServer::new(PendingReader);
    server.add_loader(TestLoader);
    server.hold([AssetPath::new("assets/images/test.png").unwrap()]);
    let mut app = App::new();
    app.insert_resource(server)
        .add_plugin(AssetPlugin)
        .add_plugin(InputPlugin::default())
        .add_plugin(UiPlugin)
        .add_system(Stage::FixedUpdate, |_| {
            panic!("a held asset blocks fixed steps")
        });
    app.startup();
    let time = app.world.resource_or_default::<Time>();
    time.paused = Some(PauseReason::Game);
    time.accumulator = time.fixed_dt * 2.0;
    app.world
        .get_resource_mut::<InputState>()
        .unwrap()
        .set_synthetic_action("pause", true);

    app.tick(1.0 / 60.0);

    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.paused, Some(PauseReason::Loading));
    assert_eq!(time.elapsed, 0.0);
}

#[test]
fn setting_a_game_pause_during_a_new_hold_does_not_advance_game_time() {
    let mut server = AssetServer::new(PendingReader);
    server.add_loader(TestLoader);
    server.hold([AssetPath::new("assets/images/test.png").unwrap()]);
    let mut app = App::new();
    app.insert_resource(server)
        .add_plugin(AssetPlugin)
        .add_system(Stage::PreUpdate, |world| {
            world.resource_or_default::<Time>().paused = Some(PauseReason::Game);
        })
        .add_system(Stage::FixedUpdate, |_| {
            panic!("a held asset blocks fixed steps")
        });
    app.tick(1.0 / 60.0);

    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.paused, Some(PauseReason::Game));
    assert_eq!(time.elapsed, 0.0);
    assert_eq!(time.accumulator, 0.0);
}
