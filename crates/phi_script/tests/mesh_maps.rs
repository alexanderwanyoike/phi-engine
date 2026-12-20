//! Scripts keep, set and read the metal and rough, occlusion and normal maps of `Mesh3D`.

use std::path::Path;

use phi_asset::AssetServer;
use phi_core::{App, Entity, Name, Transform3D};
use phi_scene::{
    Image, Material3D, Mesh3D, MeshShape3D, RenderTextureSize, RenderTextures, ScenePlugin,
    ScriptAttachment, ScriptComponents, TextureLink, TextureMapping,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

/// The game with one cube that has the script `component` and `material`.
fn start(component: &str, material: impl FnOnce(&mut App) -> Material3D) -> (App, Entity) {
    let mut app = App::new();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mesh_maps/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(64, 64))].into())
            .unwrap();
    app.insert_resource(textures);
    let material = material(&mut app);
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world
        .insert_component(entity, Mesh3D::new(MeshShape3D::Cube, material));
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    (app, entity)
}

fn image(app: &mut App, path: &str) -> TextureLink {
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    TextureLink::Image(server.load::<Image>(path).unwrap())
}

fn step(app: &mut App) {
    app.step_frames(1, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
}

#[test]
fn a_script_change_of_another_field_keeps_the_maps_of_a_scene_mesh() {
    let mut links = None;
    let (mut app, entity) = start("MetalShift", |app| {
        let metal = image(app, "assets/images/metal.png");
        let occlusion = image(app, "assets/images/occlusion.png");
        let normal = image(app, "assets/images/normal.png");
        links = Some((metal, occlusion, normal));
        Material3D {
            metallic_roughness_texture: Some(metal),
            occlusion_texture: Some(occlusion),
            occlusion_strength: 0.4,
            normal_texture: Some(normal),
            normal_scale: -0.5,
            ..Default::default()
        }
    });
    let (metal, occlusion, normal) = links.unwrap();

    step(&mut app);

    let material = &app.world.get_component::<Mesh3D>(entity).unwrap().material;
    assert_eq!(material.metallic, 0.25);
    assert_eq!(material.metallic_roughness_texture, Some(metal));
    assert_eq!(material.occlusion_texture, Some(occlusion));
    assert_eq!(material.occlusion_strength, 0.4);
    assert_eq!(material.normal_texture, Some(normal));
    assert_eq!(material.normal_scale, -0.5);
}

#[test]
fn a_script_sets_the_maps_and_reads_them_back_from_the_wire() {
    let (mut app, entity) = start("MapSetter", |_| Material3D::default());

    step(&mut app);
    step(&mut app);

    let view = app
        .world
        .get_resource::<RenderTextures>()
        .unwrap()
        .get("view")
        .unwrap()
        .0;
    let normal = image(&mut app, "assets/images/normal.png");
    let metal = image(&mut app, "assets/images/metal.png");
    let material = &app.world.get_component::<Mesh3D>(entity).unwrap().material;
    assert_eq!(material.metallic_roughness_texture, Some(metal));
    assert_eq!(material.occlusion_texture, Some(TextureLink::Render(view)));
    assert_eq!(material.normal_texture, Some(normal));
    assert_eq!(material.normal_scale, -2.0);
    assert_eq!(material.occlusion_strength, 0.5);
}

fn view(app: &App) -> TextureLink {
    let textures = app.world.get_resource::<RenderTextures>().unwrap();
    TextureLink::Render(textures.get("view").unwrap().0)
}

#[test]
fn each_map_write_alone_in_an_update_reaches_the_mesh() {
    let (mut app, entity) = start("MapSteps", |_| Material3D::default());
    let metal = image(&mut app, "assets/images/metal.png");
    let normal = image(&mut app, "assets/images/normal.png");
    let view = view(&app);
    let mut expected = Material3D::default();
    let writes: [&dyn Fn(&mut Material3D); 5] = [
        &|material| material.metallic_roughness_texture = Some(metal),
        &|material| material.occlusion_texture = Some(view),
        &|material| material.occlusion_strength = 0.5,
        &|material| material.normal_texture = Some(normal),
        &|material| material.normal_scale = -2.0,
    ];

    for (update, write) in writes.into_iter().enumerate() {
        step(&mut app);
        write(&mut expected);
        let material = &app.world.get_component::<Mesh3D>(entity).unwrap().material;
        assert_eq!(
            (
                material.metallic_roughness_texture,
                material.occlusion_texture,
                material.occlusion_strength,
                material.normal_texture,
                material.normal_scale,
            ),
            (
                expected.metallic_roughness_texture,
                expected.occlusion_texture,
                expected.occlusion_strength,
                expected.normal_texture,
                expected.normal_scale,
            ),
            "update {}",
            update + 1
        );
    }
}

#[test]
fn a_spawned_mesh_gets_the_three_maps_and_their_values() {
    let (mut app, _) = start("MapSpawner", |_| Material3D::default());

    step(&mut app);

    let metal = image(&mut app, "assets/images/metal.png");
    let normal = image(&mut app, "assets/images/normal.png");
    let spawned = app
        .world
        .entities()
        .into_iter()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "Mapped")
        })
        .expect("the script spawns Mapped");
    let material = &app.world.get_component::<Mesh3D>(spawned).unwrap().material;
    assert_eq!(material.metallic_roughness_texture, Some(metal));
    assert_eq!(material.occlusion_texture, Some(view(&app)));
    assert_eq!(material.occlusion_strength, 0.5);
    assert_eq!(material.normal_texture, Some(normal));
    assert_eq!(material.normal_scale, -2.0);
}

#[test]
fn a_bad_normal_scale_or_occlusion_strength_throws_and_a_negative_scale_is_allowed() {
    let (mut app, entity) = start("MapValueErrors", |_| Material3D {
        occlusion_strength: 0.4,
        ..Default::default()
    });

    step(&mut app);

    let material = &app.world.get_component::<Mesh3D>(entity).unwrap().material;
    assert_eq!(material.normal_scale, -0.75);
    assert_eq!(material.occlusion_strength, 0.4);
}

#[test]
fn a_change_of_mesh_source_removes_all_five_links_and_the_screen_mapping() {
    let (mut app, entity) = start("SourceChange", |app| {
        let link = image(app, "assets/images/base.png");
        Material3D {
            base_color_texture: Some(link),
            emissive_texture: Some(link),
            metallic_roughness_texture: Some(link),
            occlusion_texture: Some(link),
            normal_texture: Some(link),
            texture_mapping: TextureMapping::Screen,
            ..Default::default()
        }
    });

    step(&mut app);

    let mesh = app.world.get_component::<Mesh3D>(entity).unwrap();
    assert_eq!(
        mesh.source,
        phi_scene::MeshSource3D::Shape(MeshShape3D::Sphere)
    );
    let material = &mesh.material;
    assert_eq!(material.base_color_texture, None);
    assert_eq!(material.emissive_texture, None);
    assert_eq!(material.metallic_roughness_texture, None);
    assert_eq!(material.occlusion_texture, None);
    assert_eq!(material.normal_texture, None);
    assert_eq!(material.texture_mapping, TextureMapping::Mesh);
}
