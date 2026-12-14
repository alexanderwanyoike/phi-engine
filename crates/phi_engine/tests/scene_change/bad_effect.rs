use super::*;
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_scene::{GameMaterialLoader, MaterialPath, ProjectScreenEffects};

#[test]
fn a_mesh_in_the_screen_list_keeps_the_current_ui_and_script_instances() {
    let mut app = start();
    let path = "assets/stone.mat";
    let reader = MemoryReader::default();
    reader
        .insert(
            path,
            br#"{"kind":"mesh","shader":"assets/stone.wesl"}"#.to_vec(),
        )
        .unwrap();
    reader.insert("assets/stone.wesl", Vec::new()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GameMaterialLoader);
    server.hold([AssetPath::new(path).unwrap()]);
    server.complete_held().unwrap();
    app.insert_resource(server)
        .insert_resource(ProjectScreenEffects(vec![MaterialPath::new(path).unwrap()]));
    press_next(&mut app);
    let error = script_error(&app).unwrap();
    assert!(error.contains(path), "{error}");
    assert_eq!(names(&app), FIRST_SCENE);
    assert_eq!(layers(&app), 1);
    app.insert_resource(ProjectScreenEffects::default());
    press_next(&mut app);
    app.tick(FRAME);
    app.tick(FRAME);
    assert_eq!(names(&app), SECOND_SCENE);
    assert_eq!(script_error(&app), Some(error));
    assert_eq!(
        report(&app),
        Vec2::new(FIRST_SCENE_COMPONENTS, FIRST_SCENE_COMPONENTS + 1.0)
    );
}
