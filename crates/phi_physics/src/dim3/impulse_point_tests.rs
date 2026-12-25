//! An impulse at a point pushes a body as an impulse at its centre does, and also turns it.

use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, set_parent, Body, BodyKind, Collider3D, ColliderShape3D, KeepTransform,
    SceneCommand,
};

use crate::{PhysicsSettings, PhysicsWorld3D, QueryOptions3D, RayQuery3D};

const CENTRE: Vec3 = Vec3::new(3.0, -2.0, 1.0);
/// The box is 1 unit wide, 2 units high and 3 units deep, so its mass is 6 kg.
const MASS: f32 = 6.0;
/// The rule for a box. Around x, it is the mass times (height² + depth²) / 12.
const INERTIA: Vec3 = Vec3::new(
    MASS * (4.0 + 9.0) / 12.0,
    MASS * (1.0 + 9.0) / 12.0,
    MASS * (1.0 + 4.0) / 12.0,
);

struct Scene {
    world: World,
    physics: PhysicsWorld3D,
    crate_id: Entity,
}

impl Scene {
    /// A box in a world with no gravity. The collider is `offset` from the entity.
    fn new(rotation: Quat, offset: Vec3) -> Self {
        let mut world = World::new();
        world.insert_resource(PhysicsSettings {
            gravity: Vec3::ZERO,
            ..Default::default()
        });
        let crate_id = world.spawn();
        let transform = Transform3D {
            position: CENTRE,
            rotation,
            ..Default::default()
        };
        world.insert_component(crate_id, transform);
        let collider = Collider3D {
            shape: ColliderShape3D::Box {
                half_extents: Vec3::new(0.5, 1.0, 1.5),
            },
            offset,
            ..Default::default()
        };
        world.insert_component(crate_id, collider);
        let body = Body {
            kind: BodyKind::Dynamic,
            ..Default::default()
        };
        world.insert_component(crate_id, body);
        Self {
            world,
            physics: PhysicsWorld3D::default(),
            crate_id,
        }
    }

    /// The linear and the angular velocity after one step with the impulse.
    fn push(&mut self, impulse: Vec3, at: Option<Vec3>) -> (Vec3, Vec3) {
        let id = self.crate_id.to_u64();
        let command = SceneCommand::ApplyImpulse { id, impulse, at };
        apply_scene_command(&mut self.world, command).unwrap();
        self.physics.step(&mut self.world);
        let body = self.physics.body(self.crate_id).unwrap();
        let [linear, angular] = [body.linvel(), body.angvel()];
        (
            Vec3::from_array(linear.to_array()),
            Vec3::from_array(angular.to_array()),
        )
    }
}

fn assert_near(found: (Vec3, Vec3), expected: (Vec3, Vec3)) {
    assert!(
        found.0.abs_diff_eq(expected.0, 1e-4) && found.1.abs_diff_eq(expected.1, 1e-4),
        "{found:?} is not {expected:?}"
    );
}

/// A cube has the same inertia around each axis. The spin of another box also changes its axis in
/// the step, and that change is not part of the impulse.
#[test]
fn an_impulse_at_a_corner_moves_and_turns_a_cube() {
    let mut scene = Scene::new(Quat::IDENTITY, Vec3::ZERO);
    let half_extents = Vec3::ONE;
    let collider = scene.world.get_component_mut::<Collider3D>(scene.crate_id);
    collider.unwrap().shape = ColliderShape3D::Box { half_extents };
    let (mass, inertia) = (8.0, 8.0 * (4.0 + 4.0) / 12.0);

    let impulse = Vec3::new(8.0, 32.0, -16.0);
    let corner = Vec3::new(1.0, 1.0, -1.0);
    let turn = corner.cross(impulse) / inertia;
    assert!(turn.abs().min_element() > 1.0);
    assert_near(
        scene.push(impulse, Some(CENTRE + corner)),
        (impulse / mass, turn),
    );
}

#[test]
fn the_point_does_not_change_the_linear_momentum() {
    let impulse = Vec3::new(3.0, 12.0, -6.0);
    let (at_centre, still) = Scene::new(Quat::IDENTITY, Vec3::ZERO).push(impulse, None);
    let corner = CENTRE + Vec3::new(-0.5, 1.0, 1.5);
    let (at_corner, _) = Scene::new(Quat::IDENTITY, Vec3::ZERO).push(impulse, Some(corner));
    assert_eq!(at_centre * MASS, impulse);
    assert_eq!(at_corner, at_centre);
    assert_eq!(still, Vec3::ZERO);
}

/// After a quarter turn around z, the collider and its centre of mass are 2 units above the entity.
fn turned_scene() -> Scene {
    Scene::new(
        Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
        Vec3::new(2.0, 0.0, 0.0),
    )
}

#[test]
fn an_impulse_turns_a_body_around_its_centre_of_mass() {
    let impulse = Vec3::new(12.0, 0.0, 0.0);
    let centre_of_mass = CENTRE + Vec3::new(0.0, 2.0, 0.0);
    assert_near(
        turned_scene().push(impulse, Some(centre_of_mass)),
        (impulse / MASS, Vec3::ZERO),
    );
    assert_near(
        turned_scene().push(impulse, Some(CENTRE)),
        (impulse / MASS, Vec3::Z * 2.0 * impulse.x / INERTIA.z),
    );
}

#[test]
fn an_impulse_at_a_point_does_not_turn_a_body_with_a_locked_rotation() {
    let mut scene = Scene::new(Quat::IDENTITY, Vec3::ZERO);
    let body = scene.world.get_component_mut::<Body>(scene.crate_id);
    body.unwrap().lock_rotation = true;
    let impulse = Vec3::new(0.0, 12.0, 0.0);
    let corner = CENTRE + Vec3::new(0.5, 1.0, 1.5);
    assert_near(
        scene.push(impulse, Some(corner)),
        (impulse / MASS, Vec3::ZERO),
    );
}

#[test]
fn the_point_of_a_ray_hit_is_a_point_for_an_impulse() {
    let mut scene = Scene::new(Quat::IDENTITY, Vec3::ZERO);
    scene.physics.prepare_queries(&scene.world);
    let ray = RayQuery3D {
        from: CENTRE + Vec3::new(-4.0, 0.75, 0.0),
        direction: Vec3::X,
        max_distance: 8.0,
        options: QueryOptions3D::default(),
    };
    let hit = scene.physics.intersect_ray("test", &ray).unwrap().unwrap();
    assert_eq!(hit.entity, scene.crate_id);
    let impulse = Vec3::new(12.0, 0.0, 0.0);
    assert_near(
        scene.push(impulse, Some(hit.point)),
        (impulse / MASS, Vec3::Z * -0.75 * impulse.x / INERTIA.z),
    );
}

/// The point is in the world, and not in the space of the parent.
#[test]
fn a_parent_does_not_change_the_result() {
    let impulse = Vec3::new(3.0, 12.0, -6.0);
    let corner = CENTRE + Vec3::new(0.5, 1.0, 1.5);
    let expected = Scene::new(Quat::IDENTITY, Vec3::ZERO).push(impulse, Some(corner));

    let mut scene = Scene::new(Quat::IDENTITY, Vec3::ZERO);
    let parent = scene.world.spawn();
    let transform = Transform3D {
        position: Vec3::new(10.0, 4.0, -3.0),
        rotation: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2),
        ..Default::default()
    };
    scene.world.insert_component(parent, transform);
    let keep = KeepTransform::World;
    set_parent(&mut scene.world, scene.crate_id, Some(parent), keep).unwrap();
    assert_near(scene.push(impulse, Some(corner)), expected);
}
