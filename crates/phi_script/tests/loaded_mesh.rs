use std::path::Path;

use phi_core::{App, Transform3D};
use phi_scene::{
    Material3D, Mesh3D, MeshFileSource, MeshPath, ScenePlugin, ScriptAttachment, ScriptComponents,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn a_script_material_change_keeps_the_mesh_from_a_file() {
    let mut app = App::new();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/loaded_mesh/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let source = MeshFileSource::Asset(
        MeshPath::new("assets/models/triangle.glb#Mesh0/Primitive0").unwrap(),
    )
    .resolve(&mut app.world)
    .unwrap();
    let server = app
        .world
        .get_resource_mut::<phi_asset::AssetServer>()
        .unwrap();
    let base =
        phi_scene::TextureLink::Image(server.load::<phi_scene::Image>("assets/base.png").unwrap());
    let emissive = phi_scene::TextureLink::Image(
        server
            .load::<phi_scene::Image>("assets/emissive.png")
            .unwrap(),
    );
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        Mesh3D {
            source,
            material: Material3D {
                base_color_texture: Some(base),
                emissive_texture: Some(emissive),
                ..Material3D::default()
            },
            visible: true,
        },
    );
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "LoadedMesh".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(2, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime.last_error().is_none(), "{:?}", runtime.last_error());
    let mesh = app.world.get_component::<Mesh3D>(entity).unwrap();
    assert_eq!(mesh.source, source);
    assert_eq!(mesh.material.roughness, 0.75);
    assert_eq!(mesh.material.base_color_texture, Some(base));
    assert_eq!(mesh.material.emissive_texture, Some(emissive));
}

#[test]
fn a_script_material_change_keeps_render_texture_links_and_mapping() {
    use phi_scene::{RenderTextureSize, RenderTextures, TextureLink, TextureMapping};

    let mut app = App::new();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/loaded_mesh/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(64, 64))].into())
            .unwrap();
    let link = TextureLink::Render(textures.get("view").unwrap().0);
    app.world.insert_resource(textures);
    let source = MeshFileSource::Asset(
        MeshPath::new("assets/models/triangle.glb#Mesh0/Primitive0").unwrap(),
    )
    .resolve(&mut app.world)
    .unwrap();
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        Mesh3D {
            source,
            material: Material3D {
                base_color_texture: Some(link),
                emissive_texture: Some(link),
                texture_mapping: TextureMapping::Screen,
                ..Default::default()
            },
            visible: true,
        },
    );
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "LoadedMesh".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(2, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime.last_error().is_none(), "{:?}", runtime.last_error());
    let mesh = app.world.get_component::<Mesh3D>(entity).unwrap();
    assert_eq!(mesh.material.roughness, 0.75);
    assert_eq!(mesh.material.base_color_texture, Some(link));
    assert_eq!(mesh.material.emissive_texture, Some(link));
    assert_eq!(mesh.material.texture_mapping, TextureMapping::Screen);
}

#[test]
fn a_script_reads_and_changes_the_alpha_settings_and_mesh_path() {
    use phi_scene::{AlphaMode, MeshSource3D};

    let mut app = App::new();
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mesh_materials/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let path = MeshPath::new("assets/models/triangle.glb#Mesh0/Primitive0").unwrap();
    let source = MeshFileSource::Asset(path).resolve(&mut app.world).unwrap();
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(
        entity,
        Mesh3D {
            source,
            material: Material3D {
                alpha_mode: AlphaMode::Mask,
                alpha_cutoff: 0.25,
                double_sided: true,
                ..Material3D::default()
            },
            visible: true,
        },
    );
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "MeshMaterials".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(2, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime.last_error().is_none(), "{:?}", runtime.last_error());
    let mesh = app.world.get_component::<Mesh3D>(entity).unwrap();
    assert_eq!(mesh.material.alpha_mode, AlphaMode::Blend);
    assert_eq!(mesh.material.alpha_cutoff, 0.75);
    assert!(!mesh.material.double_sided);
    assert!(matches!(mesh.source, MeshSource3D::Asset(_)));
    let source = MeshFileSource::from_runtime(mesh.source, &app.world).unwrap();
    assert_eq!(
        source,
        MeshFileSource::Asset(
            MeshPath::new("assets/models/triangle.glb#Mesh1/Primitive0").unwrap()
        )
    );
}

#[test]
fn scripts_reject_invalid_alpha_cutoffs_at_the_call() {
    let mut app = App::new();
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mesh_alpha_error/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "MeshAlphaError".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(1, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
}

#[test]
fn scripts_reject_an_invalid_mesh_source_or_alpha_mode_at_the_call() {
    let mut app = App::new();
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mesh_value_errors/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "MeshValueErrors".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(1, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
}

#[test]
fn sdk_option_objects_refuse_a_misspelt_option_or_null() {
    let mut app = App::new();
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/option_errors/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "OptionErrors".to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    app.step_frames(1, 1.0 / 60.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
}
