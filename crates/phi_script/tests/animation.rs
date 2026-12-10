use std::path::Path;

use phi_asset::{AssetPlugin, AssetServer, MemoryReader};
use phi_core::{App, Entity, Transform3D};
use phi_scene::{
    animator_state, spawn_model, Animator, Model, ModelInstanceNode, ScenePlugin, ScriptAttachment,
    ScriptComponents,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};
use serde_json::json;

#[path = "../../phi_scene/tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../../phi_scene/tests/gltf_fixture/skinned_mesh.rs"]
mod skin;
#[path = "../../phi_scene/tests/gltf_fixture/animation.rs"]
mod tracks;

const MODEL: &str = "assets/models/strip.glb";

fn model_glb() -> Vec<u8> {
    let (mut root, mut bytes) = skin::skinned_mesh();
    let run = tracks::add_animation(&mut root, Some("Run"));
    tracks::add_track(
        &mut root,
        &mut bytes,
        run,
        tracks::Track {
            node: 1,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.0, 1.0, 0.0], [2.0, 1.0, 0.0]],
        },
    );
    glb::glb(root, bytes)
}

fn start(component: &str) -> (App, Entity, Entity) {
    let reader = MemoryReader::default();
    reader.insert(MODEL, model_glb()).unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/animator/index.ts");
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AssetPlugin)
        .add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let assets = app.world.get_resource_mut::<AssetServer>().unwrap();
    assets.load::<Model>(MODEL).unwrap();
    assets.poll();

    let actor = app.world.spawn();
    app.world.insert_component(actor, Transform3D::default());
    app.world.insert_component(
        actor,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: Default::default(),
        }]),
    );
    let instance: ModelInstanceNode =
        serde_json::from_value(json!({"model": MODEL, "name": "body"})).unwrap();
    let root = spawn_model(&mut app.world, &instance, Some(actor)).unwrap();
    assert!(app.world.get_component::<Animator>(root).is_some());
    (app, actor, root)
}

#[test]
fn a_script_plays_a_looped_clip_and_reads_the_local_state_immediately() {
    let (mut app, actor, root) = start("PlayRun");
    app.tick(0.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.first_error(), None);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        3.0
    );
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Run"));
    assert_eq!(state.from.as_deref(), Some(MODEL));
    assert!(state.looped);
    assert_eq!(state.speed, 1.0);
    assert_eq!(state.time, 0.0);
}
