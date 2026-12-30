//! The collision surface of cloth leaves out the triangles of the pinned rows.

use phi_core::{Vec3, World};
use phi_scene::{ClothPin, CollisionLayerNames};
use rapier3d::dynamics::SoftBodyBuilder;
use rapier3d::math::Vector;
use rapier3d::pipeline::PhysicsWorld as RapierWorld;

use super::cloth_tests::{model, piece, step};
use super::dim::cloth_builder;
use crate::PhysicsWorld3D;

const ROWS: usize = 6;
const COLUMNS: usize = 3;

/// The surface triangles and the number of edges of a strip with `pinned_rows`.
fn strip_surface(pinned_rows: usize) -> (Vec<[u32; 3]>, usize) {
    let mut world = World::new();
    model(&mut world, |root| {
        let mut strip = piece("strip", root, Vec3::ZERO);
        strip.pins = strip.rest_positions[..pinned_rows * COLUMNS]
            .iter()
            .map(|&place| ClothPin::Target(place))
            .collect();
        vec![strip]
    });
    let mut physics = PhysicsWorld3D::default();
    step(&mut physics, &mut world, 1);
    let handle = physics.cloth.handles().next().unwrap();
    let soft_body = &physics.rapier.soft_bodies[handle];
    (soft_body.boundary().to_vec(), soft_body.edges().len())
}

/// The structural, shear and bend edges of the Rapier cloth.
const EDGES: usize = ROWS * (COLUMNS - 1)
    + (ROWS - 1) * COLUMNS
    + 2 * (ROWS - 1) * (COLUMNS - 1)
    + ROWS * (COLUMNS - 2)
    + (ROWS - 2) * COLUMNS;

#[test]
fn the_surface_leaves_out_each_triangle_with_a_pinned_particle() {
    for pinned_rows in [1, 2] {
        let (surface, edges) = strip_surface(pinned_rows);
        let pinned = (pinned_rows * COLUMNS) as u32;
        assert!(
            surface.iter().flatten().all(|&vertex| vertex >= pinned),
            "{surface:?}"
        );
        let quads = (ROWS - 1 - pinned_rows) * (COLUMNS - 1);
        assert_eq!(surface.len(), 2 * quads);
        assert_eq!(edges, EDGES, "the springs stay");
    }
}

#[test]
fn a_piece_with_one_free_row_keeps_the_full_surface() {
    let (surface, edges) = strip_surface(ROWS - 1);
    assert_eq!(surface.len(), 2 * (ROWS - 1) * (COLUMNS - 1));
    assert_eq!(edges, EDGES);
}

/// The particles after 60 steps of a strip with two pinned rows and no contact.
fn steps_alone(builder: SoftBodyBuilder) -> Vec<[f32; 3]> {
    let mut rapier = RapierWorld::default();
    rapier.gravity = Vector::new(0.0, -9.81, 0.0);
    let handle = rapier.insert_soft_body(builder);
    for _ in 0..60 {
        rapier.step();
    }
    rapier.soft_bodies[handle]
        .particle_positions()
        .map(|position| position.to_array())
        .collect()
}

#[test]
fn the_smaller_surface_changes_no_spring_and_no_step_with_no_contact() {
    let mut strip = piece("strip", World::new().spawn(), Vec3::ZERO);
    strip.pins = strip.rest_positions[..2 * COLUMNS]
        .iter()
        .map(|&place| ClothPin::Target(place))
        .collect();
    let layers = CollisionLayerNames::default();
    let root = World::new().spawn();
    let smaller = cloth_builder(root, &strip, &layers);
    let mut full = cloth_builder(root, &strip, &layers);
    full.surface =
        SoftBodyBuilder::cloth(Vector::ZERO, Vector::X, Vector::Y, ROWS, COLUMNS).surface;
    assert!(smaller.surface.len() < full.surface.len());

    let mut rapier = RapierWorld::default();
    let a = rapier.insert_soft_body(smaller.clone());
    let b = rapier.insert_soft_body(full.clone());
    let (a, b) = (&rapier.soft_bodies[a], &rapier.soft_bodies[b]);
    let springs = |edges: &[rapier3d::dynamics::SoftBodyEdge]| {
        edges
            .iter()
            .map(|edge| (edge.vertices, edge.kind, edge.rest_length.to_bits()))
            .collect::<Vec<_>>()
    };
    assert_eq!(springs(a.edges()), springs(b.edges()));
    assert_eq!(a.dihedrals().len(), b.dihedrals().len());

    let alone = |builder: SoftBodyBuilder| {
        steps_alone(builder)
            .into_iter()
            .map(|position| position.map(f32::to_bits))
            .collect::<Vec<_>>()
    };
    assert_eq!(alone(smaller), alone(full));
}
