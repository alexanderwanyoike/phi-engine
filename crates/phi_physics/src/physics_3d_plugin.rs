use phi_core::{App, Plugin, Stage, World};
use phi_scene::PhysicsInterpolationEnabled;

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
        sync_interpolation_setting(&mut app.world);
        app.insert_resource(PhysicsWorld3D::default())
            .add_system(Stage::PreUpdate, sync_interpolation_setting)
            .add_system(Stage::FixedUpdate, |world| {
                with_physics_world(world, PhysicsWorld3D::prepare_step);
            })
            .add_system(Stage::FixedPostUpdate, |world| {
                with_physics_world(world, PhysicsWorld3D::step);
            })
            .add_system(Stage::PostUpdate, |world| {
                with_physics_world(world, |physics, world| physics.reset_on_scene_load(world));
            });
    }
}

fn sync_interpolation_setting(world: &mut World) {
    let enabled = world.resource_or_default::<PhysicsSettings>().interpolation;
    world.resource_or_default::<PhysicsInterpolationEnabled>().0 = enabled;
}

fn with_physics_world(world: &mut World, step: impl FnOnce(&mut PhysicsWorld3D, &mut World)) {
    let mut physics = world
        .remove_resource::<PhysicsWorld3D>()
        .expect("the physics plugin owns its world");
    step(&mut physics, world);
    world.insert_resource(physics);
}
