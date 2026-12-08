use std::path::Path;

use phi_core::App;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use serde_json::json;

#[test]
fn rpc_can_add_and_remove_each_shadow_marker() {
    let mut app = App::new();
    let entity = app.world.spawn();
    let mut rpc = RpcDispatcher::new(
        64,
        64,
        ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR"))),
    );
    let set = "scene.set_shadow_markers";
    let id = entity.to_u64();

    rpc.dispatch(
        &mut app,
        set,
        json!({ "id": id, "patch": { "not_shadow_caster": true } }),
    )
    .unwrap();
    rpc.dispatch(
        &mut app,
        set,
        json!({ "id": id, "patch": { "not_shadow_receiver": true } }),
    )
    .unwrap();
    let marked = rpc.dispatch(&mut app, "scene.export", json!({})).unwrap();
    assert_eq!(marked["entities"][0]["not_shadow_caster"], true);
    assert_eq!(marked["entities"][0]["not_shadow_receiver"], true);

    let invalid =
        json!({ "id": id, "patch": { "not_shadow_caster": false, "not_shadow_receiver": "off" } });
    assert!(rpc.dispatch(&mut app, set, invalid).is_err());
    let invalid_patch = json!({ "id": id, "patch": null });
    assert!(rpc.dispatch(&mut app, set, invalid_patch).is_err());
    let unchanged = rpc.dispatch(&mut app, "scene.export", json!({})).unwrap();
    assert_eq!(marked, unchanged);

    rpc.dispatch(
        &mut app,
        set,
        json!({ "id": id, "patch": { "not_shadow_caster": false, "not_shadow_receiver": false } }),
    )
    .unwrap();
    let unmarked = rpc.dispatch(&mut app, "scene.export", json!({})).unwrap();
    assert!(unmarked["entities"][0].get("not_shadow_caster").is_none());
    assert!(unmarked["entities"][0].get("not_shadow_receiver").is_none());
}
