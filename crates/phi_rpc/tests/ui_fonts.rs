use phi_core::App;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_ui::UiFonts;
use serde_json::json;

/// A test face whose capitals are 0.64 of its em size (SIL OFL 1.1, made by make-test-fonts.py).
const CAP_FROM_H: &[u8] = include_bytes!("../../phi_ui/tests/fonts/CapFromH-Regular.ttf");

#[test]
fn ui_fonts_gives_the_engine_faces_and_each_project_face() {
    let mut app = App::new();
    let fonts = UiFonts::with_fonts([("fonts/Display-Regular.ttf", CAP_FROM_H)])
        .expect("the test font loads");
    app.world.insert_resource(fonts);
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));

    let listed = rpc.dispatch(&mut app, "ui.fonts", json!({})).unwrap();

    let faces = listed["faces"].as_array().expect("a list of faces");
    let rounded = |face: &serde_json::Value| {
        let mut face = face.clone();
        let cap = face["cap_height"].as_f64().expect("a cap height");
        face["cap_height"] = json!((cap * 1000.0).round() / 1000.0);
        face
    };
    let faces: Vec<_> = faces.iter().map(rounded).collect();
    assert_eq!(
        faces,
        [
            json!({"path": null, "family": "Hanken Grotesk", "weight": 400, "style": "normal", "stretch": 5, "cap_height": 0.697}),
            json!({"path": null, "family": "Hanken Grotesk", "weight": 600, "style": "normal", "stretch": 5, "cap_height": 0.697}),
            json!({"path": "fonts/Display-Regular.ttf", "family": "Cap From H", "weight": 400, "style": "normal", "stretch": 5, "cap_height": 0.64}),
        ]
    );
}

#[test]
fn ui_fonts_gives_the_engine_faces_in_an_app_without_the_fonts_resource() {
    let mut app = App::new();
    let mut rpc = RpcDispatcher::new(64, 64, ProjectFolder::new(std::env::temp_dir()));
    app.world.insert_resource(UiFonts::new());
    let with_fonts = rpc.dispatch(&mut app, "ui.fonts", json!({})).unwrap();

    let mut app = App::new();
    let without = rpc.dispatch(&mut app, "ui.fonts", json!({})).unwrap();

    assert_eq!(without["faces"].as_array().map(Vec::len), Some(2));
    assert_eq!(without, with_fonts);
}
