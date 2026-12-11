use std::path::Path;

use phi_asset::{AssetPlugin, AssetServer, MemoryReader};
use phi_core::{App, Name, Time};
use phi_scene::{
    Image, ImageFilter, ImageLoader, ImageRegion, ScenePlugin, ScriptAttachment, ScriptComponents,
    Sprite2D,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const PATH: &str = "assets/images/sheet.png";
const OTHER: &str = "assets/images/other.png";
const FREE: &str = "assets/images/free.png";
const FIRST: ImageRegion = ImageRegion {
    x: 0,
    y: 0,
    width: 2,
    height: 2,
};
const SECOND: ImageRegion = ImageRegion { x: 2, ..FIRST };

fn start(component: &str) -> (App, phi_core::Entity) {
    let reader = MemoryReader::default();
    for path in [PATH, OTHER, FREE] {
        reader
            .insert(
                path,
                include_bytes!("fixtures/sprite_regions/sheet.png").to_vec(),
            )
            .unwrap();
    }
    let mut server = AssetServer::new(reader);
    server.add_loader(ImageLoader);
    let handle = server.load::<Image>(PATH).unwrap();
    server.load::<Image>(OTHER).unwrap();
    server.poll();
    assert!(server.assets::<Image>().get(handle).is_some());

    let mut app = App::new();
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sprite_regions/index.ts");
    app.insert_resource(server)
        .add_plugin(AssetPlugin)
        .add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(fixture)));
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        Sprite2D {
            image: Some(phi_scene::TextureLink::Image(handle)),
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

fn image_path(app: &App, sprite: &Sprite2D) -> String {
    app.world
        .get_resource::<AssetServer>()
        .unwrap()
        .path(sprite.image.unwrap().image_handle().unwrap())
        .unwrap()
        .to_string()
}

#[test]
fn the_scene_fields_reach_the_script_and_spawn_fields_reach_rust() {
    let (mut app, entity) = start("SpriteWireProbe");
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
    assert_eq!(image_path(&app, sprite), OTHER);
    assert_eq!(sprite.region, None);
    assert_eq!(sprite.filter, ImageFilter::Smooth);
    let spawned = app
        .world
        .entities()
        .iter()
        .copied()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "NewSprite")
        })
        .unwrap();
    let sprite = app.world.get_component::<Sprite2D>(spawned).unwrap();
    assert_eq!(image_path(&app, sprite), PATH);
    assert_eq!(sprite.region, Some(SECOND));
    assert_eq!(sprite.filter, ImageFilter::Pixelated);
}

#[test]
fn sdk_checks_pixel_rectangles_and_wrong_image_paths_at_the_set() {
    let (mut app, entity) = start("SpriteRangeProbe");
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    assert_eq!(
        app.world.get_component::<Sprite2D>(entity).unwrap().region,
        Some(SECOND)
    );
}

#[test]
fn an_image_can_load_freely_and_a_region_needs_its_dimensions() {
    let (mut app, entity) = start("SpriteFreeLoad");
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    assert_eq!(app.world.get_resource::<Time>().unwrap().paused, None);
    let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
    assert_eq!(image_path(&app, sprite), FREE);
    assert_eq!(sprite.region, None);
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    assert_eq!(
        app.world.get_component::<Sprite2D>(entity).unwrap().region,
        Some(SECOND)
    );
}

#[test]
fn a_scene_sprite_keeps_its_region_when_its_image_failed_to_load() {
    let (mut app, entity) = start("FailedImageSnapshot");
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<Image>("assets/images/missing.png").unwrap();
    server.poll();
    assert!(matches!(
        server.handle_state(handle),
        Some(phi_asset::LoadState::Failed(_))
    ));
    app.world
        .get_component_mut::<Sprite2D>(entity)
        .unwrap()
        .image = Some(phi_scene::TextureLink::Image(handle));
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
    assert_eq!(sprite.image, Some(phi_scene::TextureLink::Image(handle)));
    assert_eq!(sprite.region, Some(FIRST));
    assert_eq!(sprite.emissive, 0.5);
}
