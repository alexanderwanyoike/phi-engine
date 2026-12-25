//! An impulse at a point pushes a body as an impulse at its centre does, and also turns it.

use phi_core::{Entity, Transform2D, Vec2, World};
use phi_scene::{
    apply_scene_command, set_parent, Body, BodyKind, Collider2D, ColliderShape2D, KeepTransform,
    SceneCommand,
};

use crate::{PhysicsSettings, PhysicsWorld2D, QueryOptions2D, RayQuery2D};

const CENTRE: Vec2 = Vec2::new(3.0, -2.0);
/// The rectangle is 1 unit wide and 2 units high, so its mass is 2 kg.
const MASS: f32 = 2.0;
/// The rule for a rectangle, the mass times (width² + height²) / 12.
const INERTIA: f32 = MASS * (1.0 + 4.0) / 12.0;

struct Scene {
    world: World,
    physics: PhysicsWorld2D,
    crate_id: Entity,
}

impl Scene {
    /// A rectangle in a world with no gravity. The collider is `offset` from the entity.
    fn new(rotation: f32, offset: Vec2) -> Self {
        let mut world = World::new();
        world.insert_resource(PhysicsSettings {
            gravity_2d: Vec2::ZERO,
            ..Default::default()
        });
        let crate_id = world.spawn();
        let transform = Transform2D {
            position: CENTRE,
            rotation,
            ..Default::default()
        };
        world.insert_component(crate_id, transform);
        let collider = Collider2D {
            shape: ColliderShape2D::Rectangle {
                half_extents: Vec2::new(0.5, 1.0),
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
            physics: PhysicsWorld2D::default(),
            crate_id,
        }
    }

    /// The linear and the angular velocity after one step with the impulse.
    fn push(&mut self, impulse: Vec2, at: Option<Vec2>) -> (Vec2, f32) {
        let id = self.crate_id.to_u64();
        let command = SceneCommand::ApplyImpulse2D { id, impulse, at };
        apply_scene_command(&mut self.world, command).unwrap();
        self.physics.step(&mut self.world);
        let body = self.physics.body(self.crate_id).unwrap();
        (Vec2::from_array(body.linvel().to_array()), body.angvel())
    }
}

fn assert_near(found: (Vec2, f32), expected: (Vec2, f32)) {
    assert!(
        found.0.abs_diff_eq(expected.0, 1e-4) && (found.1 - expected.1).abs() < 1e-4,
        "{found:?} is not {expected:?}"
    );
}

#[test]
fn an_impulse_at_a_corner_moves_and_turns_a_box() {
    let impulse = Vec2::new(1.0, 4.0);
    let corner = Vec2::new(0.5, 1.0);
    let turn = corner.perp_dot(impulse) / INERTIA;
    assert!(turn > 1.0);
    let mut scene = Scene::new(0.0, Vec2::ZERO);
    assert_near(
        scene.push(impulse, Some(CENTRE + corner)),
        (impulse / MASS, turn),
    );
}

#[test]
fn the_point_does_not_change_the_linear_momentum() {
    let impulse = Vec2::new(1.0, 4.0);
    let (at_centre, still) = Scene::new(0.0, Vec2::ZERO).push(impulse, None);
    let corner = CENTRE + Vec2::new(-0.5, 1.0);
    let (at_corner, _) = Scene::new(0.0, Vec2::ZERO).push(impulse, Some(corner));
    assert_eq!(at_centre * MASS, impulse);
    assert_eq!(at_corner, at_centre);
    assert_eq!(still, 0.0);
}

/// After a quarter turn, the collider and its centre of mass are 2 units above the entity.
fn turned_scene() -> Scene {
    Scene::new(std::f32::consts::FRAC_PI_2, Vec2::new(2.0, 0.0))
}

#[test]
fn an_impulse_turns_a_body_around_its_centre_of_mass() {
    let impulse = Vec2::new(4.0, 0.0);
    let centre_of_mass = CENTRE + Vec2::new(0.0, 2.0);
    assert_near(
        turned_scene().push(impulse, Some(centre_of_mass)),
        (impulse / MASS, 0.0),
    );
    assert_near(
        turned_scene().push(impulse, Some(CENTRE)),
        (impulse / MASS, 2.0 * impulse.x / INERTIA),
    );
}

#[test]
fn an_impulse_at_a_point_does_not_turn_a_body_with_a_locked_rotation() {
    let mut scene = Scene::new(0.0, Vec2::ZERO);
    let body = scene.world.get_component_mut::<Body>(scene.crate_id);
    body.unwrap().lock_rotation = true;
    let impulse = Vec2::new(0.0, 4.0);
    let corner = CENTRE + Vec2::new(0.5, 1.0);
    assert_near(scene.push(impulse, Some(corner)), (impulse / MASS, 0.0));
}

#[test]
fn the_point_of_a_ray_hit_is_a_point_for_an_impulse() {
    let mut scene = Scene::new(0.0, Vec2::ZERO);
    scene.physics.prepare_queries(&scene.world);
    let ray = RayQuery2D {
        from: CENTRE + Vec2::new(-4.0, 0.75),
        direction: Vec2::X,
        max_distance: 8.0,
        options: QueryOptions2D::default(),
    };
    let hit = scene.physics.intersect_ray("test", &ray).unwrap().unwrap();
    assert_eq!(hit.entity, scene.crate_id);
    let impulse = Vec2::new(4.0, 0.0);
    assert_near(
        scene.push(impulse, Some(hit.point)),
        (impulse / MASS, -0.75 * impulse.x / INERTIA),
    );
}

/// The point is in the world, and not in the space of the parent.
#[test]
fn a_parent_does_not_change_the_result() {
    let impulse = Vec2::new(1.0, 4.0);
    let corner = CENTRE + Vec2::new(0.5, 1.0);
    let expected = Scene::new(0.0, Vec2::ZERO).push(impulse, Some(corner));

    let mut scene = Scene::new(0.0, Vec2::ZERO);
    let parent = scene.world.spawn();
    let transform = Transform2D {
        position: Vec2::new(10.0, 4.0),
        rotation: std::f32::consts::FRAC_PI_2,
        ..Default::default()
    };
    scene.world.insert_component(parent, transform);
    let keep = KeepTransform::World;
    set_parent(&mut scene.world, scene.crate_id, Some(parent), keep).unwrap();
    assert_near(scene.push(impulse, Some(corner)), expected);
}
