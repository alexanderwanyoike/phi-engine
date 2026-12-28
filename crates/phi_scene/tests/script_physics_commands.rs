use phi_core::{App, Stage, Transform2D, Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, has_root_body_3d, Body, BodyImpulses3D, BodyKind, Collider2D, Collider3D,
    CommandQueue, PhysicsFields, SceneCommand, SceneError, ScenePlugin,
};

#[test]
fn invalid_physics_fields_leave_the_existing_components_unchanged() {
    let mut world = World::new();
    let entity = world.spawn();
    world.insert_component(entity, Transform3D::default());
    world.insert_component(entity, Collider3D::default());

    let error = apply_scene_command(
        &mut world,
        SceneCommand::SetPhysics {
            id: entity.to_u64(),
            fields: Box::new(PhysicsFields {
                body: Some(Body::default()),
                collider2d: Some(Box::default()),
                ..PhysicsFields::default()
            }),
        },
    )
    .unwrap_err();
    let error = error.to_string();
    assert!(error.contains(&format!("entity {}.collider3d", entity.to_u64())));
    assert!(world.get_component::<Body>(entity).is_none());
    assert!(world.get_component::<Collider2D>(entity).is_none());
    assert_eq!(
        world.get_component::<Collider3D>(entity),
        Some(&Collider3D::default())
    );
}

#[test]
fn queued_physics_commands_report_rejections() {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform3D::default());
    app.world
        .resource_or_default::<CommandQueue>()
        .push(SceneCommand::ApplyImpulse {
            id: entity.to_u64(),
            impulse: Vec3::ONE,
            at: None,
        });
    app.add_system(Stage::Update, move |world| {
        assert!(matches!(world.read_events::<SceneError>(), [SceneError::ImpulseBody(id)] if *id == entity.to_u64()));
        assert!(world.get_resource::<BodyImpulses3D>().is_none());
    });
    app.tick(1.0 / 60.0);
}

#[test]
fn a_3d_collider_with_only_a_2d_transform_gets_no_impulse() {
    let mut world = World::new();
    let entity = world.spawn();
    let id = entity.to_u64();
    world.insert_component(entity, Transform2D::default());
    world.insert_component(entity, Collider3D::default());
    world.insert_component(
        entity,
        Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        },
    );
    assert!(matches!(
        apply_scene_command(&mut world, SceneCommand::ApplyImpulse { id, impulse: Vec3::ONE, at: None }),
        Err(SceneError::ImpulseBody(found)) if found == id
    ));
    assert!(!has_root_body_3d(&world, entity));
}

#[test]
fn impulses_require_finite_values_and_dynamic_bodies() {
    let mut world = World::new();
    let entity = world.spawn();
    let id = entity.to_u64();
    world.insert_component(entity, Transform3D::default());
    world.insert_component(entity, Body::default());
    assert!(matches!(
        apply_scene_command(&mut world, SceneCommand::ApplyImpulse { id, impulse: Vec3::ONE, at: None }),
        Err(SceneError::ImpulseBody(found)) if found == id
    ));
    world.insert_component(
        entity,
        Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        },
    );
    assert!(matches!(
        apply_scene_command(&mut world, SceneCommand::ApplyImpulse { id, impulse: Vec3::splat(f32::INFINITY), at: None }),
        Err(SceneError::ImpulseValue(found)) if found == id
    ));
    assert!(world.get_resource::<BodyImpulses3D>().is_none());
    apply_scene_command(
        &mut world,
        SceneCommand::ApplyImpulse {
            id,
            impulse: Vec3::ONE,
            at: None,
        },
    )
    .unwrap();
    let queue = world.get_resource::<BodyImpulses3D>().unwrap();
    assert_eq!(queue.0.len(), 1);
    assert_eq!(queue.0[0].entity, entity);
    assert_eq!(queue.0[0].impulse, Vec3::ONE);
}

#[test]
fn an_impulse_rejects_a_dynamic_body_below_a_singular_parent() {
    use phi_core::{Transform3D, Vec3, World};
    use phi_scene::{
        apply_scene_command, set_parent, Body, BodyImpulses3D, BodyKind, KeepTransform,
        SceneCommand,
    };

    let mut world = World::new();
    let parent = world.spawn();
    world.insert_component(
        parent,
        Transform3D::default().with_scale(Vec3::new(0.0, 1.0, 1.0)),
    );
    let child = world.spawn();
    world.insert_component(child, Transform3D::default());
    world.insert_component(
        child,
        Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        },
    );
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();

    let result = apply_scene_command(
        &mut world,
        SceneCommand::ApplyImpulse {
            id: child.to_u64(),
            impulse: Vec3::X,
            at: None,
        },
    );
    assert!(
        result.is_err(),
        "a singular parent cannot write back the physics pose"
    );
    assert!(world.get_resource::<BodyImpulses3D>().is_none());
}
