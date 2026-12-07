use phi_core::{App, Stage, Time};
use phi_scene::{export_scene, load_scene_into_world};

use super::PhysicsWorld3D;
use crate::Physics3DPlugin;

#[test]
fn a_scene_load_in_render_resets_rapier_before_the_next_step() {
    let mut app = App::new();
    app.add_plugin(Physics3DPlugin);
    app.world
        .get_resource_mut::<PhysicsWorld3D>()
        .unwrap()
        .rapier
        .integration_parameters
        .normalized_allowed_linear_error = 0.25;
    let empty_scene = export_scene(&app.world);
    let mut loaded = false;
    app.add_system(Stage::Render, move |world| {
        if !loaded {
            load_scene_into_world(world, &empty_scene).unwrap();
            loaded = true;
        }
    });

    let dt = Time::default().fixed_dt;
    app.step_frames(2, dt);
    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    assert_eq!(
        physics
            .rapier
            .integration_parameters
            .normalized_allowed_linear_error,
        PhysicsWorld3D::default()
            .rapier
            .integration_parameters
            .normalized_allowed_linear_error,
        "a completed scene load must discard the old Rapier world"
    );
}
