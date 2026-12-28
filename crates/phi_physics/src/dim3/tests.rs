use phi_core::{App, Stage, Time};
use phi_scene::{export_scene, load_scene_into_world};

use crate::Physics3DPlugin;
use crate::PhysicsWorld3D;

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
    let empty_scene = export_scene(&app.world).unwrap();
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

#[test]
fn a_collider_with_no_transform_starts_at_the_origin() {
    use phi_scene::Collider3D;
    use rapier3d::math::Vector;

    let mut app = App::new();
    app.add_plugin(Physics3DPlugin);
    let entity = app.world.spawn();
    app.world.insert_component(entity, Collider3D::default());

    app.tick(Time::default().fixed_dt);
    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    let (_, collider) = physics
        .rapier
        .colliders
        .iter()
        .next()
        .expect("a collider at the origin");
    assert_eq!(collider.translation(), Vector::ZERO);
}

#[test]
fn a_dynamic_collider_without_a_transform_writes_its_falling_pose() {
    use phi_core::Transform3D;
    use phi_scene::{Body, BodyKind, Collider3D};

    let mut app = App::new();
    app.add_plugin(Physics3DPlugin);
    let entity = app.world.spawn();
    app.world.insert_component(entity, Collider3D::default());
    app.world.insert_component(
        entity,
        Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        },
    );

    app.step_frames(3, Time::default().fixed_dt);
    let pose = app
        .world
        .get_component::<Transform3D>(entity)
        .expect("a dynamic body writes its transform");
    assert!(
        pose.position.y < 0.0,
        "the body started falling at the origin"
    );
}

#[test]
fn a_direct_kinematic_transform_edit_teleports_without_velocity() {
    use phi_core::Transform3D;
    use phi_scene::{Body, BodyKind, Collider3D};
    use rapier3d::math::Vector;

    let mut app = App::new();
    app.add_plugin(Physics3DPlugin);
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world.insert_component(entity, Collider3D::default());
    app.world.insert_component(
        entity,
        Body {
            kind: BodyKind::Kinematic,
            ..Body::default()
        },
    );

    let dt = Time::default().fixed_dt;
    app.tick(dt);
    app.world
        .insert_component(entity, Transform3D::from_xyz(3.0, 0.0, 0.0));
    app.tick(dt);

    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    let body = &physics.rapier.bodies[physics.bodies[&entity.index].handle];
    assert_eq!(body.translation(), Vector::new(3.0, 0.0, 0.0));
    assert_eq!(
        body.linvel(),
        Vector::ZERO,
        "a direct edit must not move other bodies"
    );
}

#[test]
fn the_debug_view_draws_without_registering_simulation_bodies() {
    use phi_scene::{Collider3D, DebugLines};

    let mut app = App::new();
    app.insert_resource(crate::PhysicsSettings {
        debug_view: true,
        ..Default::default()
    });
    app.add_plugin(Physics3DPlugin);
    let entity = app.world.spawn();
    app.world.insert_component(entity, Collider3D::default());

    app.tick(0.0);
    let lines = app.world.get_resource::<DebugLines>().unwrap();
    assert!(!lines.lines_3d.is_empty());
    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    assert!(
        physics.bodies.is_empty(),
        "drawing must not register a simulation body"
    );
}

#[test]
fn an_impulse_to_a_removed_entity_does_not_move_its_reused_slot() {
    use phi_core::{Transform3D, Vec3};
    use phi_scene::{apply_scene_command, Body, BodyImpulses3D, BodyKind, SceneCommand};

    let mut app = App::new();
    app.add_plugin(Physics3DPlugin);
    let old = app.world.spawn();
    let body = Body {
        kind: BodyKind::Dynamic,
        gravity_scale: 0.0,
        ..Body::default()
    };
    app.world.insert_component(old, body);
    app.world.insert_component(old, Transform3D::default());
    apply_scene_command(
        &mut app.world,
        SceneCommand::ApplyImpulse {
            id: old.to_u64(),
            impulse: Vec3::X,
            at: None,
        },
    )
    .unwrap();

    app.world.despawn(old);
    let replacement = app.world.spawn();
    assert_eq!(old.index, replacement.index);
    assert_ne!(old, replacement);
    app.world.insert_component(replacement, body);
    app.world
        .insert_component(replacement, Transform3D::default());
    app.tick(Time::default().fixed_dt);

    assert_eq!(
        app.world
            .get_component::<Transform3D>(replacement)
            .unwrap()
            .position,
        Vec3::ZERO
    );
    assert!(app
        .world
        .get_resource::<BodyImpulses3D>()
        .unwrap()
        .0
        .is_empty());
}

#[test]
fn a_queued_impulse_is_cancelled_if_its_body_is_no_longer_dynamic() {
    use phi_core::{Transform3D, Vec3};
    use phi_scene::{apply_scene_command, Body, BodyImpulses3D, BodyKind, SceneCommand};

    let mut app = App::new();
    app.add_plugin(Physics3DPlugin);
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        },
    );
    app.world.insert_component(entity, Transform3D::default());
    apply_scene_command(
        &mut app.world,
        SceneCommand::ApplyImpulse {
            id: entity.to_u64(),
            impulse: Vec3::X,
            at: None,
        },
    )
    .unwrap();
    app.world.insert_component(entity, Body::default());
    app.tick(Time::default().fixed_dt);

    assert_eq!(
        app.world
            .get_component::<Transform3D>(entity)
            .unwrap()
            .position,
        Vec3::ZERO
    );
    assert!(app
        .world
        .get_resource::<BodyImpulses3D>()
        .unwrap()
        .0
        .is_empty());
}

#[test]
fn a_kinematic_body_moving_during_a_fixed_step_pushes_a_dynamic_body() {
    use crate::PhysicsSettings;
    use phi_core::Transform3D;
    use phi_scene::{Body, BodyKind, Collider3D};

    let mut app = App::new();
    app.add_plugin(Physics3DPlugin);
    app.insert_resource(PhysicsSettings {
        gravity: phi_core::Vec3::ZERO,
        ..PhysicsSettings::default()
    });
    let pusher = app.world.spawn();
    app.world.insert_component(pusher, Transform3D::default());
    app.world.insert_component(pusher, Collider3D::default());
    app.world.insert_component(
        pusher,
        Body {
            kind: BodyKind::Kinematic,
            ..Body::default()
        },
    );
    let pushed = app.world.spawn();
    app.world
        .insert_component(pushed, Transform3D::from_xyz(1.0, 0.0, 0.0));
    app.world.insert_component(pushed, Collider3D::default());
    app.world.insert_component(
        pushed,
        Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        },
    );

    let dt = Time::default().fixed_dt;
    app.tick(dt);
    app.add_system(Stage::FixedUpdate, move |world| {
        world
            .get_component_mut::<Transform3D>(pusher)
            .unwrap()
            .position
            .x += 0.1;
    });
    app.step_frames(5, dt);

    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    let kinematic = &physics.rapier.bodies[physics.bodies[&pusher.index].handle];
    assert!(
        (kinematic.linvel().x - 0.1 / dt).abs() < 0.01,
        "motion must give the body velocity"
    );
    let dynamic = &physics.rapier.bodies[physics.bodies[&pushed.index].handle];
    assert!(
        dynamic.translation().x > 1.2,
        "the kinematic body must push the dynamic body"
    );
}

#[test]
fn a_fixed_step_interpolation_reset_marks_a_kinematic_teleport() {
    use crate::PhysicsSettings;
    use phi_core::{Transform3D, Vec3};
    use phi_scene::{apply_scene_command, Body, BodyKind, Collider3D, SceneCommand};
    use rapier3d::math::Vector;

    for interpolation in [false, true] {
        let mut app = App::new();
        app.add_plugin(Physics3DPlugin);
        app.insert_resource(PhysicsSettings {
            gravity: Vec3::ZERO,
            interpolation,
            ..Default::default()
        });
        let entity = app.world.spawn();
        app.world.insert_component(entity, Transform3D::default());
        app.world.insert_component(entity, Collider3D::default());
        app.world.insert_component(
            entity,
            Body {
                kind: BodyKind::Kinematic,
                ..Body::default()
            },
        );

        let dt = Time::default().fixed_dt;
        app.tick(dt);
        app.add_system(Stage::FixedUpdate, move |world| {
            world
                .get_component_mut::<Transform3D>(entity)
                .unwrap()
                .position
                .x = 5.0;
            apply_scene_command(
                world,
                SceneCommand::ResetPhysicsInterpolation {
                    id: entity.to_u64(),
                },
            )
            .unwrap();
        });
        app.tick(dt);

        let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
        let body = &physics.rapier.bodies[physics.bodies[&entity.index].handle];
        assert_eq!(body.translation(), Vector::new(5.0, 0.0, 0.0));
        assert_eq!(
            body.linvel(),
            Vector::ZERO,
            "an explicit reset must teleport even if interpolation is off"
        );
    }
}

#[test]
fn sync_reads_each_physics_entity_once_and_skips_scenery() {
    use phi_core::{Transform3D, World};
    use phi_scene::{Body, CharacterBody, Collider2D, Collider3D, Material3D, Mesh3D, MeshShape3D};

    let mut world = World::new();
    let body = world.spawn();
    world.insert_component(body, Transform3D::from_xyz(1.0, 2.0, 3.0));
    world.insert_component(body, Body::default());
    for _ in 0..1000 {
        let prop = world.spawn();
        world.insert_component(prop, Transform3D::default());
        world.insert_component(prop, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
    }
    let wall = world.spawn();
    world.insert_component(wall, Collider3D::default());
    let player = world.spawn();
    world.insert_component(player, CharacterBody::default());
    world.insert_component(player, Collider3D::default());
    let sprite = world.spawn();
    world.insert_component(sprite, Collider2D::default());

    let mut physics = PhysicsWorld3D::default();
    physics.prepare_queries(&world);
    assert_eq!(
        physics.body(body).unwrap().translation().to_array(),
        [1.0, 2.0, 3.0]
    );
    assert!(physics.body(wall).unwrap().is_fixed());
    assert!(physics.body(player).unwrap().is_kinematic());
    assert!(physics.body(sprite).is_none());
    assert_eq!(physics.input_reads, 3);
}
