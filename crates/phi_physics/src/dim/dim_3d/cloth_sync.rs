//! The soft bodies of `ClothBody` in the 3D physics step (ADR 0026).

use std::collections::{BTreeMap, BTreeSet};

use phi_core::{Entity, Vec3, World};
use phi_scene::{world_transform_3d, ClothBody, ClothBodyPiece, ClothPin, CollisionLayerNames};
use rapier3d::dynamics::{
    RigidBodyHandle, RigidBodySet, SoftBody, SoftBodyBuilder, SoftBodyHandle, SoftBodyMaterial,
    SpringCoefficients,
};
use rapier3d::geometry::{ColliderBuilder, InteractionGroups};
use rapier3d::math::{Pose, Vector};
use rapier3d::pipeline::PhysicsWorld as RapierWorld;

use super::rapier_math::vector;
use crate::dim3::body::PhysicsBody;
use crate::dim3::collider::collision_groups;

/// The spring frequency of a stiffness of 1, from the tuning of the first cloth prototype.
pub(crate) const CLOTH_STIFFEST_HZ: f32 = 650.0;

/// More solver substeps for the particles. In a turn of 160 degrees in 0.5 s, the longest row edge
/// of a tail became 1.41 times its rest length with 0, 1.33 with 2 and 1.25 with 6. 2 cost 0.1 to
/// 0.45 ms more for each step with contacts.
pub(crate) const CLOTH_EXTRA_ITERATIONS: usize = 2;

/// The soft bodies of each model root, by the index of the entity.
#[derive(Default)]
pub(crate) struct ClothSync {
    models: BTreeMap<u32, ClothModel>,
}

struct ClothModel {
    root: Entity,
    pieces: Vec<SoftPiece>,
}

struct SoftPiece {
    name: String,
    build: u64,
    handle: SoftBodyHandle,
    /// The followed body and its Rapier pose at the end of the last step.
    followed_at_step_end: Option<(Entity, Pose)>,
    /// What each pinned particle does in Rapier now, in the order of the pins.
    held: Vec<Held>,
}

/// The state in Rapier of one pinned particle.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    /// Pinned, with a target or at its place.
    Pinned,
    /// Attached to the body `handle` at `place` in the space of its pose.
    On {
        handle: RigidBodyHandle,
        place: Vec3,
    },
}

impl ClothSync {
    /// Makes, removes and pins the soft bodies before the Rapier step. Rapier needs the same
    /// insertion order on each target, so the models go by entity index and their pieces by
    /// the list.
    pub(crate) fn sync(
        &mut self,
        world: &World,
        layers: &CollisionLayerNames,
        bodies: &BTreeMap<u32, PhysicsBody>,
        rapier: &mut RapierWorld,
    ) {
        let models: BTreeMap<u32, (Entity, &ClothBody)> = world
            .query::<ClothBody>()
            .into_iter()
            .map(|(root, body)| (root.index, (root, body)))
            .collect();
        self.models.retain(|index, model| {
            // A despawn and a spawn in one phase can use the same index again.
            let stays = models
                .get(index)
                .is_some_and(|(root, _)| *root == model.root);
            if !stays {
                for piece in &model.pieces {
                    rapier.remove_soft_body(piece.handle);
                }
            }
            stays
        });
        for (index, (root, body)) in models {
            let model = self.models.entry(index).or_insert_with(|| ClothModel {
                root,
                pieces: Vec::new(),
            });
            model.pieces.retain(|piece| {
                let stays = body.pieces.iter().any(|entry| entry.name == piece.name);
                if !stays {
                    rapier.remove_soft_body(piece.handle);
                }
                stays
            });
            let mut old = std::mem::take(&mut model.pieces);
            for entry in &body.pieces {
                let found = old.iter().position(|piece| piece.name == entry.name);
                // The teleport comes first, so that a build that keeps the particles takes them
                // from the new place.
                let mut piece = match found.map(|at| old.remove(at)) {
                    Some(piece) => {
                        teleport(&piece, bodies, rapier);
                        if piece.build == entry.build {
                            piece
                        } else {
                            build(root, entry, Some(piece), layers, rapier)
                        }
                    }
                    None => build(root, entry, None, layers, rapier),
                };
                pin(
                    &mut rapier.soft_bodies[piece.handle],
                    &mut piece.held,
                    entry,
                    bodies,
                    &rapier.bodies,
                );
                model.pieces.push(piece);
            }
        }
    }

    pub(crate) fn has_soft_bodies(&self) -> bool {
        self.models.values().any(|model| !model.pieces.is_empty())
    }

    /// The number of particles of cloth attached to a body.
    pub(crate) fn attachments(&self, rapier: &RapierWorld) -> usize {
        self.models
            .values()
            .flat_map(|model| &model.pieces)
            .map(|piece| {
                rapier.soft_bodies[piece.handle]
                    .particle_attachments()
                    .len()
            })
            .sum()
    }

    /// Copies the particles into the entries after the Rapier step and after the poses of the
    /// bodies are written.
    pub(crate) fn write_back(
        &mut self,
        world: &mut World,
        bodies: &BTreeMap<u32, PhysicsBody>,
        rapier: &RapierWorld,
    ) {
        let stopped = rapier.quarantine().soft_bodies();
        for model in self.models.values_mut() {
            let anchors: Vec<_> = world
                .get_component::<ClothBody>(model.root)
                .map(|body| {
                    body.pieces
                        .iter()
                        .map(|entry| world_transform_3d(world, entry.anchor))
                        .collect()
                })
                .unwrap_or_default();
            let Some(body) = world.get_component_mut::<ClothBody>(model.root) else {
                continue;
            };
            // The sync left the soft pieces in the order of the entries.
            for ((entry, anchor), piece) in
                body.pieces.iter_mut().zip(anchors).zip(&mut model.pieces)
            {
                piece.followed_at_step_end = entry.followed.and_then(|followed| {
                    let body = physics_body(bodies, followed)?;
                    Some((followed, *rapier.bodies[body.handle].position()))
                });
                let soft_body = &rapier.soft_bodies[piece.handle];
                if stopped.contains(&piece.handle) {
                    tracing::warn!(
                        model = ?model.root,
                        piece = %entry.name,
                        "Cloth stopped by a value that is not finite. Its bones keep their last \
                         pose until the piece starts again"
                    );
                }
                if !soft_body.is_enabled() {
                    continue;
                }
                entry.positions.clear();
                entry.positions.extend(
                    soft_body
                        .particle_positions()
                        .map(|position| Vec3::from_array(position.to_array())),
                );
                entry.anchor_at_step_end = anchor;
            }
        }
    }

    /// Rapier does not apply a new gravity to a soft body that sleeps.
    pub(crate) fn wake_up(&self, rapier: &mut RapierWorld) {
        for model in self.models.values() {
            for piece in &model.pieces {
                rapier.soft_bodies[piece.handle].wake_up();
            }
        }
    }

    /// A soft body that sleeps keeps its old contacts, so a changed excepted pair of its model
    /// wakes it. `models` has the entities as `Entity::to_u64`.
    pub(crate) fn wake_models(&self, models: &BTreeSet<u64>, rapier: &mut RapierWorld) {
        let woken = self
            .models
            .values()
            .filter(|model| models.contains(&model.root.to_u64()));
        for model in woken {
            for piece in &model.pieces {
                rapier.soft_bodies[piece.handle].wake_up();
            }
        }
    }

    /// For a scene change, which makes a new Rapier world.
    pub(crate) fn clear(&mut self) {
        self.models.clear();
    }

    #[cfg(test)]
    pub(crate) fn handles(&self) -> impl Iterator<Item = SoftBodyHandle> + '_ {
        self.models
            .values()
            .flat_map(|model| &model.pieces)
            .map(|piece| piece.handle)
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.models.is_empty()
    }
}

/// The friction of the surface, from the tuning of the first cloth prototype.
pub(crate) const CLOTH_FRICTION: f32 = 0.15;

/// The collider of the surface of the soft body. Rapier takes the shape from the cloth.
fn surface(root: Entity, entry: &ClothBodyPiece, layers: &CollisionLayerNames) -> ColliderBuilder {
    let groups = match collision_groups(&entry.layers, entry.mask.as_deref(), layers) {
        Ok(groups) => groups,
        Err(name) => {
            tracing::warn!(?root, piece = %entry.name, name, "cloth has an unknown collision layer");
            InteractionGroups::none()
        }
    };
    ColliderBuilder::ball(0.0)
        .friction(CLOTH_FRICTION)
        .collision_groups(groups)
        .user_data(u128::from(root.to_u64()))
}

/// The Rapier cloth of the entry, at its rest positions.
pub(crate) fn cloth_builder(
    root: Entity,
    entry: &ClothBodyPiece,
    layers: &CollisionLayerNames,
) -> SoftBodyBuilder {
    let columns = entry.columns as usize;
    let rows = entry.rest_positions.len() / columns;
    let material = SoftBodyMaterial {
        edge_softness: SpringCoefficients::new(CLOTH_STIFFEST_HZ * entry.stretch_stiffness, 1.0),
        bend_softness: SpringCoefficients::new(CLOTH_STIFFEST_HZ * entry.bend_stiffness, 1.0),
        ..SoftBodyMaterial::default()
    };
    let builder = SoftBodyBuilder::cloth(Vector::ZERO, Vector::X, Vector::Y, rows, columns);
    let triangles = free_surface(&builder.surface, entry.pins.len() as u32);
    builder
        .surface(triangles)
        .positions(entry.rest_positions.iter().copied().map(vector).collect())
        .pinned_particles(0..entry.pins.len() as u32)
        .material(material)
        .mass(entry.mass)
        .linear_damping(entry.damping)
        .particle_radius(shortest_edge(&entry.rest_positions, columns) / 2.0)
        .additional_solver_iterations(CLOTH_EXTRA_ITERATIONS)
        .user_data(u128::from(root.to_u64()))
        .surface_collider(surface(root, entry, layers))
}

/// The triangles of `surface` with no pinned particle. A contact with a pinned particle fights its
/// pin, and an attached particle loses: the holding body pushes a collar inside it out. The first
/// free row still collides through the next quads. A piece with one free row keeps the full
/// surface, because it has no triangle without a pin.
fn free_surface(surface: &[[u32; 3]], pins: u32) -> Vec<[u32; 3]> {
    let free: Vec<[u32; 3]> = surface
        .iter()
        .copied()
        .filter(|triangle| triangle.iter().all(|&vertex| vertex >= pins))
        .collect();
    if free.is_empty() {
        surface.to_vec()
    } else {
        free
    }
}

/// A new soft body for the entry. It takes the particles of `old` if the entry keeps them and
/// `old` is healthy, and otherwise it starts from the rest positions.
fn build(
    root: Entity,
    entry: &ClothBodyPiece,
    old: Option<SoftPiece>,
    layers: &CollisionLayerNames,
    rapier: &mut RapierWorld,
) -> SoftPiece {
    let particles = old.and_then(|old| {
        let soft_body = rapier.remove_soft_body(old.handle)?;
        (entry.keeps_particles
            && soft_body.is_enabled()
            && soft_body.num_particles() == entry.rest_positions.len())
        .then(|| particles(&soft_body))
    });
    let handle = rapier.insert_soft_body(cloth_builder(root, entry, layers));
    let soft_body = &mut rapier.soft_bodies[handle];
    match particles {
        Some(particles) => {
            for (index, (position, velocity)) in particles.into_iter().enumerate() {
                soft_body.set_particle_position(index, position);
                soft_body.set_particle_velocity(index, velocity);
            }
        }
        None => {
            // So that the first step has no gap between a pinned particle and its pin. The pins
            // then put an attached particle on its body.
            for (index, pin) in entry.pins.iter().enumerate() {
                if let ClothPin::Target(place) = *pin {
                    soft_body.set_particle_position(index, vector(place));
                }
            }
        }
    }
    SoftPiece {
        name: entry.name.clone(),
        build: entry.build,
        handle,
        followed_at_step_end: None,
        held: vec![Held::Pinned; entry.pins.len()],
    }
}

fn physics_body(bodies: &BTreeMap<u32, PhysicsBody>, entity: Entity) -> Option<&PhysicsBody> {
    bodies
        .get(&entity.index)
        .filter(|body| body.entity == entity)
}

/// After a teleport of the followed body, each particle moves with the change of the Rapier pose
/// of that body since the last step, and stops. So the cloth keeps its shape and gets no speed.
/// The body is the one of the last step, because a ragdoll that starts or stops in the phase of
/// the teleport changes the followed body, and the old body teleported with the character.
fn teleport(piece: &SoftPiece, bodies: &BTreeMap<u32, PhysicsBody>, rapier: &mut RapierWorld) {
    let Some((followed, old)) = piece.followed_at_step_end else {
        return;
    };
    let Some(body) = physics_body(bodies, followed) else {
        return;
    };
    let new = *rapier.bodies[body.handle].position();
    if !body.teleport_since_step || new == old {
        return;
    }
    let change = new * old.inverse();
    let soft_body = &mut rapier.soft_bodies[piece.handle];
    for index in 0..soft_body.num_particles() {
        let place = change.transform_point(soft_body.particle_position(index));
        soft_body.set_particle_position(index, place);
        soft_body.set_particle_velocity(index, Vector::ZERO);
    }
    soft_body.wake_up();
}

fn particles(soft_body: &SoftBody) -> Vec<(Vector, Vector)> {
    soft_body
        .particle_positions()
        .zip(soft_body.particle_velocities())
        .collect()
}

/// A pinned particle with no target in a step moves at its velocity, so each step sets each
/// target, also when it did not move. Rapier keeps the place of an attachment from the time of
/// the call and gives no write access to it, and a second attach adds a second attachment. So
/// each change of a pin detaches the particle first, and a new place moves it before the attach.
fn pin(
    soft_body: &mut SoftBody,
    held: &mut [Held],
    entry: &ClothBodyPiece,
    bodies: &BTreeMap<u32, PhysicsBody>,
    rigid: &RigidBodySet,
) {
    for (index, pin) in entry.pins.iter().enumerate() {
        let wanted = match *pin {
            ClothPin::Target(_) => None,
            ClothPin::Attached { body, place } => {
                // A body that has no Rapier body now holds the particle where it is.
                physics_body(bodies, body).map(|body| Held::On {
                    handle: body.handle,
                    place,
                })
            }
        };
        match wanted {
            Some(on) if held[index] == on => {}
            Some(on @ Held::On { handle, place }) => {
                soft_body.detach_particle(index);
                if held[index] == Held::Pinned {
                    soft_body.set_particle_pinned(index, false);
                }
                let at = rigid[handle].position().transform_point(vector(place));
                soft_body.set_particle_position(index, at);
                soft_body.attach_particle(index, handle, rigid);
                held[index] = on;
            }
            Some(Held::Pinned) | None => {
                if held[index] != Held::Pinned {
                    soft_body.detach_particle(index);
                    soft_body.set_particle_pinned(index, true);
                    held[index] = Held::Pinned;
                }
                if let ClothPin::Target(place) = *pin {
                    soft_body.set_particle_kinematic_target(index, vector(place));
                }
            }
        }
    }
}

/// The shortest edge along a row or a column. Half of it is the particle radius of the Rapier
/// cloth.
fn shortest_edge(positions: &[Vec3], columns: usize) -> f32 {
    let along_rows = positions
        .windows(2)
        .enumerate()
        .filter(|(index, _)| (index + 1) % columns != 0)
        .map(|(_, pair)| pair[0].distance(pair[1]));
    let along_columns = positions
        .iter()
        .zip(positions.iter().skip(columns))
        .map(|(a, b)| a.distance(*b));
    along_rows
        .chain(along_columns)
        .fold(f32::INFINITY, f32::min)
}
