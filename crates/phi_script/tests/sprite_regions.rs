use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::App;
use phi_scene::{
    Image, ImageFilter, ImageLoader, ImageRegion, ScenePlugin, ScriptAttachment, ScriptComponents,
    Sprite2D,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const PATH: &str = "assets/images/sheet.png";
const FIRST: ImageRegion = ImageRegion {
    x: 0,
    y: 0,
    width: 2,
    height: 2,
};
const SECOND: ImageRegion = ImageRegion { x: 2, ..FIRST };

fn start(component: &str) -> (App, phi_core::Entity) {
    let reader = MemoryReader::default();
    reader
        .insert(
            PATH,
            include_bytes!("fixtures/sprite_regions/sheet.png").to_vec(),
        )
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(ImageLoader);
    let handle = server.load::<Image>(PATH).unwrap();
    server.poll();
    assert!(server.assets::<Image>().get(handle).is_some());

    let mut app = App::new();
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sprite_regions/index.ts");
    app.insert_resource(server)
        .add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(fixture)));
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        Sprite2D {
            image: Some(handle),
            region: Some(FIRST),
            filter: ImageFilter::Pixelated,
            ..Default::default()
        },
    );
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: Default::default(),
        }]),
    );
    (app, entity)
}

#[test]
fn a_script_sets_the_region_of_an_image_sprite() {
    let (mut app, entity) = start("SpriteRegionChange");
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
    assert_eq!(sprite.region, Some(SECOND));
}
