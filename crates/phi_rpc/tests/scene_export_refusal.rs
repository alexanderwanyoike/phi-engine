//! `scene.export` gives the error of the loader to an agent in place of a file that the loader
//! refuses.

#[path = "physics_tools/agent.rs"]
mod agent;
#[path = "physics_tools/game.rs"]
mod game;
#[path = "physics_tools/project.rs"]
mod project;

use agent::Agent;
use phi_core::{Name, Transform2D, Transform3D};
use phi_scene::{set_parent, Body, Collider2D, KeepTransform};
use serde_json::json;

/// Rust code puts the floor below a 2D paddle, as a script can with a new parent.
#[test]
fn an_export_of_a_3d_collider_below_a_2d_body_gives_the_error_with_the_entity() {
    let mut agent = Agent::with_scene("falling-3d.scn");
    let world = &mut agent.app.world;
    let paddle = world.spawn();
    world.insert_component(paddle, Name("Paddle".to_owned()));
    world.insert_component(paddle, Transform2D::default());
    world.insert_component(paddle, Transform3D::default());
    world.insert_component(paddle, Body::default());
    world.insert_component(paddle, Collider2D::default());
    let floor = world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Floor")
        .unwrap()
        .0;
    set_parent(world, floor, Some(paddle), KeepTransform::Local).unwrap();
    let error = agent.error("scene.export", json!({}));
    let place = format!("entity {} \"Floor\".collider3d: ", floor.to_u64());
    assert!(error.message.starts_with(&place), "{}", error.message);
}
