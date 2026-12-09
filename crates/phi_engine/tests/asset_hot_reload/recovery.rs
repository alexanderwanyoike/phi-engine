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

#[cfg(unix)]
#[test]
fn retargeting_a_file_alias_only_reloads_its_changed_resolution() {
    use std::os::unix::fs::symlink;

    const SECOND: &str = "assets/images/second.png";
    const ALIAS: &str = "assets/images/alias.png";
    const SIBLING: &str = "assets/images/sibling.png";
    let project = project();
    let root = project.path();
    fs::write(root.join(IMAGE), RED).unwrap();
    fs::write(root.join(SECOND), BLUE).unwrap();
    symlink("nested/hero.png", root.join(ALIAS)).unwrap();
    symlink("nested/hero.png", root.join(SIBLING)).unwrap();
    let mut app = start(root);
    let alias = load::<Image>(&mut app, ALIAS);
    let unchanged = [
        load::<Image>(&mut app, IMAGE),
        load::<Image>(&mut app, SECOND),
        load::<Image>(&mut app, SIBLING),
    ];
    let initial = version(&app, alias);
    let versions = unchanged.map(|handle| version(&app, handle));

    let temporary = root.join("assets/images/.new-alias");
    symlink("second.png", &temporary).unwrap();
    fs::rename(temporary, root.join(ALIAS)).unwrap();
    wait_for(&mut app, "the retargeted alias did not reload", |app| {
        version(app, alias) > initial
            && unchanged
                .iter()
                .all(|&handle| matches!(server(app).handle_state(handle), Some(LoadState::Ready)))
    });
    assert_eq!(
        &server(&app)
            .assets::<Image>()
            .get(alias)
            .unwrap()
            .mips()
            .unwrap()[0][..4],
        &[30, 60, 230, 255]
    );
    assert_eq!(unchanged.map(|handle| version(&app, handle)), versions);
}

#[cfg(unix)]
#[test]
fn an_alias_to_a_hidden_target_reloads_without_adding_a_name() {
    use std::os::unix::fs::symlink;

    const HIDDEN: &str = "assets/images/.source.png";
    const ALIAS: &str = "assets/images/alias.png";
    let project = project();
    let root = project.path();
    let file = root.join(HIDDEN);
    fs::write(&file, RED).unwrap();
    symlink(".source.png", root.join(ALIAS)).unwrap();
    let mut app = start(root);
    let handle = load::<Image>(&mut app, ALIAS);
    let initial = version(&app, handle);

    save(&file, BLUE);
    wait_for(
        &mut app,
        "the hidden target did not reload its alias",
        |app| version(app, handle) > initial,
    );
    let names = fs::read_to_string(root.join(phi_engine::NAMES_FILE)).unwrap();
    assert!(!names.contains(ALIAS));
    assert!(!names.contains(HIDDEN));
}
