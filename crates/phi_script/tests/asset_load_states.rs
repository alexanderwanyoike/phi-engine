use std::path::Path;

use phi_asset::{
    AssetError, AssetKind, AssetLoader, AssetPlugin, AssetServer, DependencyBytes, LoadContext,
    MemoryReader,
};
use phi_core::{App, Entity, Transform2D};
use phi_scene::{PrefabDocument, PrefabLibrary, ScriptAttachment, ScriptComponents};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const FRAME: f32 = 1.0 / 60.0;

struct Loader;
impl AssetLoader for Loader {
    fn extensions(&self) -> &'static [&'static str] {
        &["png"]
    }

    fn load(
        &self,
        bytes: &[u8],
        _: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        if bytes.is_empty() {
            return Err(AssetError::Parse {
                path: context.path().to_string(),
                kind: AssetKind::Image,
                cause: "the image has no pixels".to_owned(),
            });
        }
        context.set_asset(bytes.to_vec());
        Ok(())
    }
}

fn start(component: &str) -> (App, Entity) {
    let reader = MemoryReader::default();
    reader.insert("assets/images/good.png", vec![42]).unwrap();
    reader
        .insert("assets/images/broken.png", Vec::new())
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(Loader);
    let entry =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/asset_state_sdk/index.ts");
    let room: PrefabDocument = serde_json::from_value(serde_json::json!({
        "version": 16,
        "root": {"name": "room", "sprite2d": {"color": {"r": 1, "g": 1, "b": 1, "a": 1}, "emissive": 1,
            "shape": "quad", "visible": true, "image": "assets/images/missing.png"}}
    }))
    .unwrap();
    let mut app = App::new();
    app.insert_resource(server)
        .insert_resource(
            PrefabLibrary::new(std::collections::BTreeMap::from([(
                "prefabs/room.pfb".to_owned(),
                room,
            )]))
            .unwrap(),
        )
        .add_plugin(AssetPlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: Default::default(),
        }]),
    );
    (app, entity)
}

fn script_error(app: &App) -> Option<String> {
    app.world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .last_error()
        .map(str::to_owned)
}

fn x(app: &App, entity: Entity) -> f32 {
    app.world
        .get_component::<Transform2D>(entity)
        .unwrap()
        .position
        .x
}

#[test]
fn a_script_reads_the_reason_of_a_missing_and_a_broken_file() {
    let (mut app, entity) = start("LoadStates");
    app.step_frames(4, FRAME);
    assert_eq!(script_error(&app), None);
    assert_eq!(x(&app, entity), 1.0);
}

#[test]
fn the_load_state_refuses_a_path_that_is_not_an_asset_or_a_prefab() {
    let (mut app, entity) = start("InvalidStatePath");
    app.tick(FRAME);
    assert_eq!(script_error(&app), None);
    assert_eq!(x(&app, entity), 1.0);
}
