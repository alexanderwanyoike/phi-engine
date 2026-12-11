use std::path::Path;

use phi_core::{App, Transform2D};
use phi_scene::{
    RenderTextureSize, RenderTextures, ScenePlugin, ScriptAttachment, ScriptComponents, Sprite2D,
    TextureLink,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn a_script_factor_change_keeps_the_render_texture_of_a_sprite() {
    let mut app = App::new();
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/render_texture_sprite/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(64, 64))].into())
            .unwrap();
    let link = TextureLink::Render(textures.get("view").unwrap().0);
    app.insert_resource(textures);
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        Sprite2D {
            image: Some(link),
            ..Default::default()
        },
    );
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "Screen".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(2, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime.last_error().is_none(), "{:?}", runtime.last_error());
    let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
    assert_eq!(sprite.emissive, 0.75);
    assert_eq!(sprite.image, Some(link));
}
