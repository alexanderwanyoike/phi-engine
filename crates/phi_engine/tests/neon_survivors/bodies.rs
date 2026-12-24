//! The bolts, the enemies and the crystals of Neon Survivors are kinematic bodies with a sensor
//! on their own layer.

use phi_core::{App, Entity, Tag};
use phi_engine::scene::{Body, BodyKind, Collider2D};

use crate::{assert_no_script_error, run_for, start_after_loads};

fn tagged(app: &App, wanted: &str) -> Vec<Entity> {
    app.world
        .query::<Tag>()
        .into_iter()
        .filter(|(_, tag)| tag.0 == wanted)
        .map(|(entity, _)| entity)
        .collect()
}

/// Each entity with the tag is a kinematic body with a sensor on `layer` that detects `mask`.
fn assert_sensors(app: &App, tag: &str, layer: &str, mask: &[&str]) {
    let entities = tagged(app, tag);
    assert!(!entities.is_empty(), "no entity with the tag {tag}");
    for entity in entities {
        let body = app.world.get_component::<Body>(entity);
        assert_eq!(
            body.map(|body| body.kind),
            Some(BodyKind::Kinematic),
            "the body of a {tag}"
        );
        let collider = app
            .world
            .get_component::<Collider2D>(entity)
            .unwrap_or_else(|| panic!("a {tag} has no 2D collider"));
        assert!(collider.sensor, "the collider of a {tag} is not a sensor");
        assert_eq!(collider.layers, [layer], "the layers of a {tag}");
        let mask = mask.iter().map(|&name| name.to_owned()).collect();
        assert_eq!(collider.mask, Some(mask), "the mask of a {tag}");
    }
}

#[test]
fn a_bolt_an_enemy_and_a_crystal_each_have_a_sensor_on_their_layer() {
    let mut app = start_after_loads();
    // The player shoots at once, because the first enemies are near.
    run_for(&mut app, 0.5);

    assert_no_script_error(&app);
    assert_sensors(&app, "projectile", "projectile", &["enemy"]);
    assert_sensors(&app, "enemy", "enemy", &["player", "projectile"]);
    assert_sensors(&app, "pickup", "pickup", &["player"]);
}
