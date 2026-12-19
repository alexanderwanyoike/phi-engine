use std::{cell::Cell, path::Path, rc::Rc};

use phi_asset::{
    AssetError, AssetLoader, AssetPath, AssetPlugin, AssetServer, DependencyBytes, FileReader,
    LoadContext, ReadResult,
};
use phi_core::{App, PauseReason, Stage, Time};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const PATH: &str = "assets/images/fixture.png";
const FRAME: f32 = 1.0 / 60.0;

struct Reader {
    ready: Rc<Cell<bool>>,
    pending: Vec<AssetPath>,
}

impl FileReader for Reader {
    fn start(&mut self, path: &AssetPath) {
        self.pending.push(path.clone());
    }

    fn poll(&mut self) -> Vec<ReadResult> {
        if self.ready.get() {
            self.pending
                .drain(..)
                .map(|path| (path, Ok(vec![42])))
                .collect()
        } else {
            Vec::new()
        }
    }
}

struct Loader;
impl AssetLoader for Loader {
    fn extensions(&self) -> &'static [&'static str] {
        &["png", "vfx"]
    }

    fn load(
        &self,
        bytes: &[u8],
        _: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        context.set_asset(bytes.to_vec());
        Ok(())
    }
}

fn start(fixture: &str, entry: &str) -> (App, Rc<Cell<bool>>) {
    let ready = Rc::new(Cell::new(false));
    let mut server = AssetServer::new(Reader {
        ready: ready.clone(),
        pending: Vec::new(),
    });
    server.add_loader(Loader);
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(fixture)
        .join(entry);
    let mut app = App::new();
    app.insert_resource(server)
        .add_plugin(AssetPlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(path)));
    (app, ready)
}

#[test]
fn a_preload_holds_fixed_steps_until_its_asset_is_ready() {
    let (mut app, ready) = start("preload_wire", "index.js");
    let steps = Rc::new(Cell::new(0));
    let counter = steps.clone();
    app.add_system(Stage::FixedUpdate, move |_| counter.set(counter.get() + 1));
    app.tick(3.0 * FRAME);
    assert_eq!(
        app.world.get_resource::<Time>().unwrap().paused,
        Some(PauseReason::Loading)
    );
    assert_eq!(
        steps.get(),
        1,
        "the preload stops later fixed steps in this frame"
    );
    let elapsed = app.world.get_resource::<Time>().unwrap().elapsed;
    app.step_frames(3, FRAME);
    assert_eq!(steps.get(), 1);
    assert_eq!(app.world.get_resource::<Time>().unwrap().elapsed, elapsed);
    ready.set(true);
    app.tick(FRAME);
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(
        server.state(&AssetPath::new(PATH).unwrap()),
        Some(&phi_asset::LoadState::Ready)
    );
    assert!(steps.get() > 1);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
}

#[test]
fn state_changes_are_sent_at_step_start_and_retried_until_accepted() {
    use phi_scene::Camera2D;

    let (mut app, ready) = start("preload_states", "index.js");
    app.world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .load::<Vec<u8>>(PATH)
        .unwrap();
    app.tick(FRAME);
    assert_eq!(
        app.world
            .get_resource::<Camera2D>()
            .map(|camera| camera.position.x),
        Some(1.0)
    );
    app.tick(FRAME);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    ready.set(true);
    app.tick(FRAME);
    assert_eq!(
        app.world
            .get_resource::<Camera2D>()
            .map(|camera| camera.position.x),
        Some(2.0)
    );
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .unwrap();
    assert!(error.contains("Reject the first ready step"), "{error}");
    app.tick(FRAME);
    assert_eq!(
        app.world.get_resource::<Camera2D>().unwrap().position.x,
        2.0
    );
}

fn attach(app: &mut App, component: &str) -> phi_core::Entity {
    use phi_core::Transform2D;
    use phi_scene::{ScriptAttachment, ScriptComponents};

    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: Default::default(),
        }]),
    );
    entity
}

#[test]
fn sdk_reads_the_asset_and_prefab_state_at_step_start() {
    use phi_core::{Transform2D, Vec2};
    use phi_scene::{PrefabDocument, PrefabLibrary};

    let (mut app, ready) = start("preload_sdk", "index.ts");
    let prefab: PrefabDocument = serde_json::from_value(serde_json::json!({
        "version": 8, "root": { "name": "Room" }
    }))
    .unwrap();
    app.insert_resource(
        PrefabLibrary::new(std::collections::BTreeMap::from([(
            "prefabs/room.pfb".to_owned(),
            prefab,
        )]))
        .unwrap(),
    );
    let entity = attach(&mut app, "AssetProbe");
    app.tick(FRAME);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    assert_eq!(
        app.world
            .get_component::<Transform2D>(entity)
            .unwrap()
            .position,
        Vec2::new(0.0, 1.0)
    );
    assert_eq!(
        app.world.get_resource::<Time>().unwrap().paused,
        Some(PauseReason::Loading)
    );
    ready.set(true);
    app.tick(FRAME);
    assert_eq!(
        app.world
            .get_component::<Transform2D>(entity)
            .unwrap()
            .position,
        Vec2::ONE
    );
    assert_eq!(app.world.get_resource::<Time>().unwrap().paused, None);
}

#[test]
fn a_preload_from_a_failed_script_step_is_not_repeated() {
    let (mut app, _) = start("preload_sdk", "index.ts");
    attach(&mut app, "FailedPreload");
    app.tick(FRAME);
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .unwrap();
    assert!(error.contains("Reject this preload"), "{error}");
    app.step_frames(3, FRAME);
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(server.state(&AssetPath::new(PATH).unwrap()), None);
    assert!(!server.is_holding());
}

#[test]
fn an_invalid_prefab_does_not_start_a_partial_preload_or_stop_other_commands() {
    let (mut app, _) = start("preload_invalid", "index.js");
    app.tick(FRAME);
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(server.state(&AssetPath::new(PATH).unwrap()), None);
    assert!(!server.is_holding());
    assert_eq!(
        app.world
            .get_resource::<phi_scene::Camera2D>()
            .unwrap()
            .position
            .x,
        3.0
    );
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .unwrap();
    assert!(error.contains("prefabs/missing.pfb"), "{error}");
}

#[test]
fn asset_service_rejects_invalid_paths_at_the_call() {
    let (mut app, _) = start("preload_sdk", "index.ts");
    attach(&mut app, "InvalidAssetPaths");
    app.tick(FRAME);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    assert!(!app
        .world
        .get_resource::<AssetServer>()
        .unwrap()
        .is_holding());
}

#[test]
fn sdk_preloads_an_effect_file() {
    let (mut app, _) = start("preload_sdk", "index.ts");
    attach(&mut app, "EffectPreload");
    app.tick(FRAME);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert!(server.is_holding());
    assert!(server
        .state(&AssetPath::new("assets/effects/burst.vfx").unwrap())
        .is_some());
}
