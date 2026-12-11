use std::path::Path;

use phi_asset::AssetServer;
use phi_core::{App, Name, Transform3D};
use phi_scene::{
    GameMaterial, Image, Material3D, MaterialParamValue, MaterialParams, Mesh3D, MeshFileSource,
    MeshMaterialParams, MeshPath, MeshShape3D, MeshSource3D, RenderTextureSize, RenderTextures,
    ScenePlugin, ScriptAttachment, ScriptComponents, TextureLink, TextureMapping,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn scripts_read_change_clear_and_spawn_material_texture_links() {
    let mut app = App::new();
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mesh_texture_links/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(64, 64))].into())
            .unwrap();
    let view = TextureLink::Render(textures.get("view").unwrap().0);
    app.insert_resource(textures);
    let source = MeshFileSource::Asset(
        MeshPath::new("assets/models/triangle.glb#Mesh0/Primitive0").unwrap(),
    )
    .resolve(&mut app.world)
    .unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let label = TextureLink::Image(
        server
            .load::<Image>("assets/models/triangle.glb#Texture0")
            .unwrap(),
    );
    let file = TextureLink::Image(server.load::<Image>("assets/base.png").unwrap());
    let game_material = server
        .load::<GameMaterial>("assets/materials/game.mat")
        .unwrap();
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        Mesh3D {
            source,
            material: Material3D {
                base_color_texture: Some(label),
                emissive_texture: Some(view),
                texture_mapping: TextureMapping::Screen,
                file: Some(game_material),
                ..Default::default()
            },
            visible: true,
        },
    );
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "MeshTextureLinks".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    let params: MaterialParams<TextureLink> = [(
        "tint".to_owned(),
        MaterialParamValue::Color([0.3, 0.5, 0.7, 1.0]),
    )]
    .into();
    app.world.insert_component(
        entity,
        MeshMaterialParams::new(Some(game_material), params.clone()),
    );
    for (base, emissive, mapping) in [
        (Some(label), Some(view), TextureMapping::Screen),
        (Some(file), None, TextureMapping::Mesh),
        (Some(view), Some(file), TextureMapping::Screen),
        (None, None, TextureMapping::Mesh),
    ] {
        app.step_frames(1, 1.0 / 60.0);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(runtime.last_error(), None);
        let mesh = app.world.get_component::<Mesh3D>(entity).unwrap();
        assert_eq!(mesh.material.roughness, 0.75);
        assert_eq!(mesh.material.base_color_texture, base);
        assert_eq!(mesh.material.emissive_texture, emissive);
        assert_eq!(mesh.material.texture_mapping, mapping);
        assert_eq!(
            mesh.material.file,
            Some(game_material),
            "script changed a material file it cannot see"
        );
        let stored = app
            .world
            .get_component::<MeshMaterialParams>(entity)
            .unwrap();
        assert_eq!(
            stored.for_file(mesh.material.file).unwrap().as_ref(),
            &params
        );
    }
    assert_eq!(
        app.world.get_component::<Mesh3D>(entity).unwrap().source,
        MeshSource3D::Shape(MeshShape3D::Cube)
    );
    let spawned = app
        .world
        .entities()
        .into_iter()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|name| name.0 == "Screen")
        })
        .unwrap();
    let material = app.world.get_component::<Mesh3D>(spawned).unwrap().material;
    assert_eq!(material.base_color_texture, Some(view));
    assert_eq!(material.emissive_texture, Some(file));
    assert_eq!(material.texture_mapping, TextureMapping::Screen);
    assert_eq!(material.file, None);
}
