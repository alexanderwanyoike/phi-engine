//! A hidden tree is not in the frame: its meshes, sprites, lights and particles.

use std::collections::BTreeSet;

use phi_core::{App, Color, Entity, Transform2D, Transform3D, Vec3, World};
use phi_render::{with_current_frame, FrameDesc, RenderPlugin};
use phi_scene::{
    set_parent, Hidden, KeepTransform, LayerMask, Material3D, Mesh3D, MeshShape3D, ParticleBlend,
    ParticleDraw, ParticleDraws, ParticleInstance, ParticleLook, ParticlePlace, ParticleQuadKind,
    PointLight, ScenePlugin, Shape2D, SpotLight, Sprite2D,
};

/// The entities of one tree that draw. Its lights have no entity in the frame.
struct Tree {
    root_3d: Entity,
    mesh: Entity,
    emitter: Entity,
    root_2d: Entity,
    sprite: Entity,
}

fn child<T: 'static>(world: &mut World, parent: Entity, transform: T) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, transform);
    set_parent(world, entity, Some(parent), KeepTransform::Local).unwrap();
    entity
}

fn tree(world: &mut World) -> Tree {
    let root_3d = world.spawn();
    world.insert_component(root_3d, Transform3D::default());
    let mesh = child(world, root_3d, Transform3D::default());
    world.insert_component(
        mesh,
        Mesh3D::new(MeshShape3D::Cube, Material3D::emissive(Color::WHITE, 1.0)),
    );
    let point_light = child(world, root_3d, Transform3D::default());
    world.insert_component(point_light, PointLight::new(Color::WHITE, 1.0, 5.0));
    let spot_light = child(world, root_3d, Transform3D::default());
    world.insert_component(
        spot_light,
        SpotLight {
            color: Color::WHITE,
            intensity: 1.0,
            range: 3.0,
            inner_angle: 0.25,
            outer_angle: 0.5,
            shadows: true,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
            shadow_caster_layers: LayerMask::ALL,
        },
    );
    let emitter = child(world, root_3d, Transform3D::default());
    let root_2d = world.spawn();
    world.insert_component(root_2d, Transform2D::default());
    let sprite = child(world, root_2d, Transform2D::default());
    world.insert_component(sprite, Sprite2D::new(Color::WHITE, 1.0, Shape2D::Circle));
    Tree {
        root_3d,
        mesh,
        emitter,
        root_2d,
        sprite,
    }
}

fn draw(entity: Entity, start: u32) -> ParticleDraw {
    ParticleDraw {
        entity,
        emitter: 0,
        place: ParticlePlace::ThreeD { centre: Vec3::ZERO },
        blend: ParticleBlend::Add,
        look: ParticleLook::Shape(Shape2D::Circle),
        quad: ParticleQuadKind::Billboard,
        flipbook: None,
        emissive: 1.0,
        soft_distance: 0.0,
        instances: start..start + 1,
    }
}

/// A shown tree and a hidden tree, with the particle draws of both emitters.
fn world() -> (World, Tree, Tree) {
    let mut world = World::new();
    let shown = tree(&mut world);
    let hidden = tree(&mut world);
    world.insert_component(hidden.root_3d, Hidden);
    world.insert_component(hidden.root_2d, Hidden);
    world.insert_resource(ParticleDraws {
        draws: vec![draw(shown.emitter, 0), draw(hidden.emitter, 1)],
        instances: vec![ParticleInstance::default(); 2],
    });
    (world, shown, hidden)
}

/// The entities whose particles the main 3D camera draws.
fn emitters(frame: &FrameDesc) -> Vec<Entity> {
    let draws = frame.particles.draws_3d(&frame.camera_3d);
    draws.into_iter().map(|(draw, _)| draw.entity).collect()
}

/// The entities of the meshes, sprites and particle draws of a frame, and the number of each kind
/// of light.
fn drawn(frame: &FrameDesc) -> (BTreeSet<u64>, usize, usize) {
    let entities = frame
        .meshes
        .iter()
        .filter_map(|mesh| mesh.entity)
        .chain(frame.sprites.iter().filter_map(|sprite| sprite.entity))
        .chain(emitters(frame))
        .map(Entity::to_u64)
        .collect();
    (entities, frame.point_lights.len(), frame.spot_lights.len())
}

fn shown_entities(tree: &Tree) -> BTreeSet<u64> {
    BTreeSet::from([tree.mesh, tree.sprite, tree.emitter].map(Entity::to_u64))
}

#[test]
fn the_frame_of_now_leaves_out_a_hidden_tree() {
    let (world, shown, _) = world();
    let frame = FrameDesc::extract(&world);
    assert_eq!(drawn(&frame), (shown_entities(&shown), 1, 1));
}

#[test]
fn the_frame_of_the_extract_step_leaves_out_a_hidden_tree() {
    let (world, shown, _) = world();
    let mut app = App::new();
    app.world = world;
    app.add_plugin(ScenePlugin).add_plugin(RenderPlugin);
    app.step_frames(1, 1.0 / 60.0);
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    assert_eq!(drawn(frame), (shown_entities(&shown), 1, 1));
}

#[test]
fn a_hidden_parent_turns_off_its_point_light_and_spot_light() {
    let (mut world, _, hidden) = world();
    world.remove_component::<Hidden>(hidden.root_3d);
    let lights = |world: &World| {
        let frame = FrameDesc::extract(world);
        (frame.point_lights.len(), frame.spot_lights.len())
    };
    assert_eq!(lights(&world), (2, 2));
    world.insert_component(hidden.root_3d, Hidden);
    assert_eq!(lights(&world), (1, 1));
}

/// A capture reuses the particle draws of the last step, and `hidden` can change after it.
#[test]
fn a_capture_shows_the_particles_of_a_tree_as_hidden_is_now() {
    let (world, shown, hidden) = world();
    let mut app = App::new();
    app.world = world;
    app.add_plugin(ScenePlugin).add_plugin(RenderPlugin);
    app.step_frames(1, 1.0 / 60.0);
    app.world.insert_component(shown.root_3d, Hidden);
    app.world.remove_component::<Hidden>(hidden.root_3d);
    let captured = with_current_frame(&mut app.world, |frame, _| emitters(frame));
    assert_eq!(captured, [hidden.emitter]);
}
