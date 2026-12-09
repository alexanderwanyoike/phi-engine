use super::*;
use phi_asset::LoadState;
use phi_scene::Model;
use tracing_subscriber::layer::SubscriberExt;

#[test]
fn a_model_notice_survives_a_failed_save_until_its_dependency_is_repaired() {
    let project = model_project();
    let root = project.path();
    let mut app = start(root);
    let handle = load::<Model>(&mut app, MODEL);
    let initial = version(&app, handle);
    let events = Events::default();
    let subscriber = tracing_subscriber::registry().with(events.clone());
    tracing::subscriber::with_default(subscriber, || {
        let missing = root.join("assets/models/new.bin");
        let mut data: serde_json::Value = serde_json::from_slice(&model_file(2.0)).unwrap();
        data["buffers"][0]["uri"] = "new.bin".into();
        save(&root.join(MODEL), &serde_json::to_vec(&data).unwrap());
        wait_for(
            &mut app,
            "the missing dependency did not fail the model",
            |app| matches!(server(app).handle_state(handle), Some(LoadState::Failed(_))),
        );
        assert_eq!(version(&app, handle), initial);
        assert_eq!(events.count(MODEL, "next scene load"), 0);

        save(&missing, &vertices(0.5));
        wait_for(
            &mut app,
            "the repaired dependency did not reload the model",
            |app| version(app, handle) > initial,
        );
        let model = server(&app).assets::<Model>();
        assert_eq!(
            model.get(handle).unwrap().nodes()[0].transform.position.x,
            2.0
        );
        assert_eq!(events.count(MODEL, "next scene load"), 1);
    });
}
