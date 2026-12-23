use phi_core::{App, Entity, Time, Transform3D, Vec3};
use phi_scene::{Body, BodyKind, Collider3D, CollisionLayerNames};
use rapier3d::geometry::{ColliderHandle, Group, InteractionGroups, InteractionTestMode, Ray};
use rapier3d::math::Vector;
use rapier3d::pipeline::QueryFilter;

use crate::PhysicsWorld3D;
use crate::{Physics3DPlugin, PhysicsSettings};

fn app() -> App {
    let mut app = App::new();
    app.insert_resource(PhysicsSettings {
        gravity: Vec3::ZERO,
        debug_view: false,
        interpolation: true,
        layers: CollisionLayerNames::new(
            ["world", "player", "trigger", "props"]
                .map(str::to_owned)
                .to_vec(),
        )
        .unwrap(),
        ..Default::default()
    });
    app.add_plugin(Physics3DPlugin);
    app
}

fn spawn(app: &mut App, x: f32, kind: BodyKind, data: Collider3D) -> Entity {
    let entity = app.world.spawn();
    app.world
        .insert_component(entity, Transform3D::from_xyz(x, 0.0, 0.0));
    app.world.insert_component(
        entity,
        Body {
            kind,
            ..Body::default()
        },
    );
    app.world.insert_component(entity, data);
    entity
}

fn collider(physics: &PhysicsWorld3D, entity: Entity) -> ColliderHandle {
    physics
        .rapier
        .colliders
        .iter()
        .find(|(_, collider)| collider.user_data == u128::from(entity.to_u64()))
        .unwrap()
        .0
}

#[test]
fn a_sensor_overlaps_only_the_layer_in_its_mask() {
    let mut app = app();
    let sensor = spawn(
        &mut app,
        0.0,
        BodyKind::Static,
        Collider3D {
            sensor: true,
            layers: vec!["trigger".to_owned()],
            mask: Some(vec!["player".to_owned()]),
            ..Collider3D::default()
        },
    );
    let player = spawn(
        &mut app,
        -0.6,
        BodyKind::Dynamic,
        Collider3D {
            layers: vec!["player".to_owned()],
            ..Collider3D::default()
        },
    );
    let prop = spawn(
        &mut app,
        0.6,
        BodyKind::Dynamic,
        Collider3D {
            layers: vec!["props".to_owned()],
            ..Collider3D::default()
        },
    );
    app.tick(Time::default().fixed_dt);

    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    let sensor = collider(physics, sensor);
    assert_eq!(
        physics
            .rapier
            .intersection_pair(sensor, collider(physics, player)),
        Some(true)
    );
    assert_ne!(
        physics
            .rapier
            .intersection_pair(sensor, collider(physics, prop)),
        Some(true)
    );
}

#[test]
fn a_ray_mask_ignores_a_closer_collider_on_another_layer() {
    let mut app = app();
    spawn(
        &mut app,
        2.0,
        BodyKind::Static,
        Collider3D {
            layers: vec!["props".to_owned()],
            ..Collider3D::default()
        },
    );
    let wall = spawn(&mut app, 4.0, BodyKind::Static, Collider3D::default());
    app.tick(Time::default().fixed_dt);

    let physics = app.world.get_resource::<PhysicsWorld3D>().unwrap();
    let filter = QueryFilter::default().groups(InteractionGroups::new(
        Group::ALL,
        Group::GROUP_1,
        InteractionTestMode::And,
    ));
    let ray = Ray::new(Vector::ZERO, Vector::X);
    let (hit, _) = physics.rapier.cast_ray(&ray, 10.0, true, filter).unwrap();
    assert_eq!(hit, collider(physics, wall));
}
