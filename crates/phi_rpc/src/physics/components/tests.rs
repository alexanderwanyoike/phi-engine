use phi_core::{Transform2D, World};
use phi_scene::{Body, Collider2D};
use serde_json::{json, Value};

use super::{set_body, set_collider};
use crate::INVALID_PARAMS;

/// The dispatcher checks the schema before it calls the tools. The tools do not depend on that.
#[test]
fn a_tool_takes_only_an_object_or_null_for_its_component() {
    let mut world = World::new();
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::default());
    world.insert_component(entity, Body::default());
    world.insert_component(entity, Collider2D::default());
    let id = entity.to_u64();
    let wrong = [
        json!("dynamic"),
        json!(5),
        json!([]),
        json!(true),
        json!("{}"),
    ];
    for value in wrong {
        let error = set_body(&mut world, json!({ "id": id, "body": value })).unwrap_err();
        assert_eq!(error.code, INVALID_PARAMS);
        assert_eq!(
            error.message,
            "physics.set_body: body must be an object or null"
        );
        let params = json!({ "id": id, "dimension": "2d", "collider": value });
        let error = set_collider(&mut world, params).unwrap_err();
        assert_eq!(error.code, INVALID_PARAMS);
        assert_eq!(
            error.message,
            "physics.set_collider: collider must be an object or null"
        );
    }
    let error = set_body(&mut world, json!({ "id": id })).unwrap_err();
    assert_eq!(error.message, "physics.set_body: missing field `body`");
    assert!(world.get_component::<Body>(entity).is_some());
    assert!(world.get_component::<Collider2D>(entity).is_some());

    set_body(&mut world, json!({ "id": id, "body": Value::Null })).unwrap();
    assert!(world.get_component::<Body>(entity).is_none());
}
