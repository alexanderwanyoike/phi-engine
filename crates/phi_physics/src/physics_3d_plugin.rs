use phi_core::{App, Plugin, Stage, World};

use crate::body_3d::KinematicSync;
use crate::physics_world_3d::PhysicsWorld3D;
use crate::PhysicsSettings;

/// Runs the 3D simulation once after each fixed script update.
#[derive(Debug, Default, Clone, Copy)]
pub struct Physics3DPlugin;

impl Plugin for Physics3DPlugin {
    fn name(&self) -> &'static str {
        "phi_physics_3d"
    }

    fn build(&self, app: &mut App) {
        let layers = app
            .world
            .resource_or_default::<PhysicsSettings>()
            .layers
            .clone();
        app.insert_resource(layers)
            .insert_resource(PhysicsWorld3D::default())
            .add_system(Stage::FixedUpdate, |world| {
                with_physics_world(world, |physics, world| {
                    physics.sync(world, KinematicSync::Teleport)
                });
            })
            .add_system(Stage::FixedPostUpdate, |world| {
                with_physics_world(world, PhysicsWorld3D::step);
            })
            .add_system(Stage::PostUpdate, |world| {
                with_physics_world(world, |physics, world| physics.reset_on_scene_load(world));
            });
    }
}

fn with_physics_world(world: &mut World, step: impl FnOnce(&mut PhysicsWorld3D, &mut World)) {
    let mut physics = world
        .remove_resource::<PhysicsWorld3D>()
        .expect("the physics plugin owns its world");
    step(&mut physics, world);
    world.insert_resource(physics);
}
