use std::collections::{BTreeMap, HashSet};

use phi_core::{Entity, World};
use phi_scene::{
    ancestors, joined_body, joint_pose_now, physics_dimension, Joint, JointDrive3D, JointKind,
    JointPose, JointRest,
};

use super::body::PhysicsBody;
use super::compound_colliders::explicit_body;
use super::dim::rapier::dynamics::{ImpulseJointHandle, RigidBodyHandle};
use super::dim::rapier::math::Pose;
use super::dim::{self, body_stretch, rapier_math, RapierWorld, Transform, Vect};
use super::loose_joint::loose_joint_warning;

/// Chains of light and heavy bodies need them. The number comes from tests with the joints of a
/// human body.
const MORE_SOLVER_ITERATIONS: usize = 4;

/// The Rapier joint of each entity with a `Joint`.
#[derive(Default)]
pub(crate) struct Joints {
    made: BTreeMap<u32, MadeJoint>,
    /// The bodies with more solver iterations.
    precise: HashSet<RigidBodyHandle>,
    /// The joints without two bodies in the last sync, so that each logs once.
    loose: HashSet<Entity>,
}

struct MadeJoint {
    source: JointSource,
    handle: ImpulseJointHandle,
    /// The frames on the other body and on the own body, and the kind, as Rapier has them.
    frames: [Pose; 2],
    kind: JointKind,
    limit_unit: f32,
    is_driven: bool,
}

/// What a Rapier joint comes from.
struct JointSource {
    entity: Entity,
    /// The other body.
    other: Entity,
    /// The handles of the other body and of the own body.
    bodies: [RigidBodyHandle; 2],
    joint: Joint,
    rest: JointPose,
    /// The scale of each transform in the chain of the entity. A turn of a body does not change
    /// it, but it changes the last bits of the scale in the world.
    scales: Vec<Vect>,
}

impl JointSource {
    /// If the frames of the old joint are still correct. New limits do not change them.
    fn has_same_frames(&self, old: &Self) -> bool {
        self.entity == old.entity
            && self.bodies == old.bodies
            && self.rest == old.rest
            && self.joint.anchor == old.joint.anchor
            && has_same_axis(&self.joint.kind, &old.joint.kind)
            && self.scales == old.scales
    }
}

fn has_same_axis(new: &JointKind, old: &JointKind) -> bool {
    match (new, old) {
        (JointKind::Fixed, JointKind::Fixed) => true,
        (JointKind::Hinge { axis: new, .. }, JointKind::Hinge { axis: old, .. })
        | (JointKind::Ball { axis: new, .. }, JointKind::Ball { axis: old, .. })
        | (JointKind::Slider { axis: new, .. }, JointKind::Slider { axis: old, .. }) => new == old,
        _ => false,
    }
}

impl Joints {
    pub(crate) fn sync(
        &mut self,
        world: &World,
        bodies: &BTreeMap<u32, PhysicsBody>,
        rapier: &mut RapierWorld,
    ) {
        let sources = self.sources(world, bodies, rapier);
        self.made.retain(|index, made| {
            // Rapier removes the joints of a body that goes.
            let exists = rapier.impulse_joints.contains(made.handle);
            let keep = exists
                && sources
                    .get(index)
                    .is_some_and(|source| source.has_same_frames(&made.source));
            if exists && !keep {
                rapier.remove_impulse_joint(made.handle);
            }
            keep
        });
        // Rapier determinism needs the same insertion order on each target.
        for (index, source) in sources {
            match self.made.get_mut(&index) {
                Some(made) => made.update(world, source, rapier),
                None => {
                    let is_placed = bodies[&index].is_placed;
                    if let Some(made) = MadeJoint::new(world, source, is_placed, rapier) {
                        self.made.insert(index, made);
                    }
                }
            }
        }
        self.set_solver_iterations(rapier);
    }

    fn sources(
        &mut self,
        world: &World,
        bodies: &BTreeMap<u32, PhysicsBody>,
        rapier: &RapierWorld,
    ) -> BTreeMap<u32, JointSource> {
        let was_loose = std::mem::take(&mut self.loose);
        let mut sources = BTreeMap::new();
        for (entity, joint) in world.query::<Joint>() {
            let has_body = explicit_body(world, entity);
            // Without a body and a collider, only the transform tells the dimension.
            let is_here = physics_dimension(world, entity) == Some(dim::DIMENSION)
                || (!has_body && world.get_component::<Transform>(entity).is_some());
            if !joint.enabled || !is_here {
                continue;
            }
            let other = joined_body(world, entity).filter(|_| has_body);
            let Some(other) = other else {
                if !was_loose.contains(&entity) {
                    tracing::warn!("{}", loose_joint_warning(world, entity));
                }
                self.loose.insert(entity);
                continue;
            };
            let handle = |entity: Entity| {
                let body = bodies.get(&entity.index)?;
                (body.entity == entity).then_some(body.handle)
            };
            // Physics passes over a body below a scale of zero, and warns about it.
            let (Some(other_body), Some(own_body)) = (handle(other), handle(entity)) else {
                continue;
            };
            let bodies = [other_body, own_body];
            // A joint of two bodies that physics does not move only costs time in the solver.
            if !bodies.iter().any(|&body| rapier.bodies[body].is_dynamic()) {
                continue;
            }
            let Some(rest) = world.get_component::<JointRest>(entity) else {
                continue;
            };
            let source = JointSource {
                entity,
                other,
                bodies,
                joint: *joint,
                rest: rest.pose,
                scales: std::iter::once(entity)
                    .chain(ancestors(world, entity))
                    .map_while(|entity| world.get_component::<Transform>(entity))
                    .map(|transform| transform.scale)
                    .collect(),
            };
            sources.insert(entity.index, source);
        }
        sources
    }

    fn set_solver_iterations(&mut self, rapier: &mut RapierWorld) {
        let was_precise = std::mem::take(&mut self.precise);
        for made in self.made.values() {
            for body in made.source.bodies {
                if self.precise.insert(body) && !was_precise.contains(&body) {
                    rapier.bodies[body].set_additional_solver_iterations(MORE_SOLVER_ITERATIONS);
                }
            }
        }
        for &body in was_precise.difference(&self.precise) {
            if let Some(body) = rapier.bodies.get_mut(body) {
                body.set_additional_solver_iterations(0);
            }
        }
    }
}

impl MadeJoint {
    fn new(
        world: &World,
        source: JointSource,
        is_placed: bool,
        rapier: &mut RapierWorld,
    ) -> Option<Self> {
        let stretch = body_stretch(world, source.entity);
        let own_frame = dim::own_frame(&source.joint, stretch);
        let now = if is_placed {
            dim::joined_pose(
                joint_pose_now(world, source.entity)?,
                body_stretch(world, source.other),
            )?
        } else {
            pose_in_other(&source, rapier)
        };
        let drive = world.get_component::<JointDrive3D>(source.entity);
        let (frame, kind) = match drive.and_then(|drive| driven(world, &source, own_frame, drive)) {
            Some(driven) => driven,
            None => (
                locked_frame(world, &source, own_frame, now)?,
                source.joint.kind,
            ),
        };
        let frames = [frame, own_frame];
        let limit_unit = dim::limit_unit(&source.joint, stretch);
        let data = dim::rapier_joint(&kind, frames, limit_unit)?;
        let [other, own] = source.bodies;
        Some(Self {
            handle: rapier.insert_impulse_joint(other, own, data),
            is_driven: drive.is_some(),
            source,
            frames,
            kind,
            limit_unit,
        })
    }

    /// A drive moves the locked axes and widens the limits in each step. When it goes, the locked
    /// axes take the poses of that moment.
    fn update(&mut self, world: &World, source: JointSource, rapier: &mut RapierWorld) {
        let own_frame = self.frames[1];
        let drive = world.get_component::<JointDrive3D>(source.entity);
        let wanted = match drive.and_then(|drive| driven(world, &source, own_frame, drive)) {
            Some(driven) => Some(driven),
            None if self.is_driven => {
                let now = pose_in_other(&source, rapier);
                locked_frame(world, &source, own_frame, now).map(|frame| (frame, source.joint.kind))
            }
            None => Some((self.frames[0], source.joint.kind)),
        };
        self.is_driven = drive.is_some();
        self.source = source;
        let Some((frame, kind)) = wanted else {
            return;
        };
        // Rapier wakes the sleeping bodies of a joint after each `get_mut`. So equal bits must not
        // reach it, and a powered rig with a still clip can sleep.
        if rapier_math::pose_bits(frame) == rapier_math::pose_bits(self.frames[0])
            && kind == self.kind
        {
            return;
        }
        self.frames[0] = frame;
        self.kind = kind;
        let data = dim::rapier_joint(&kind, self.frames, self.limit_unit);
        let joint = rapier.impulse_joints.get_mut(self.handle, true);
        if let (Some(joint), Some(data)) = (joint, data) {
            joint.data = data;
        }
    }
}

/// The pose of the own body in the other body in Rapier.
fn pose_in_other(source: &JointSource, rapier: &RapierWorld) -> Pose {
    let [other, own] = source.bodies.map(|body| rapier.bodies[body].position());
    other.inverse() * *own
}

/// The frame on the other body for the pose `now` of the own body in it.
fn locked_frame(world: &World, source: &JointSource, own_frame: Pose, now: Pose) -> Option<Pose> {
    let rest = dim::joined_pose(source.rest, body_stretch(world, source.other))?;
    Some(dim::locked_frame(
        &source.joint.kind,
        rest * own_frame,
        now * own_frame,
    ))
}

/// The frame on the other body and the widened kind at the pose of the drive.
fn driven(
    world: &World,
    source: &JointSource,
    own_frame: Pose,
    drive: &JointDrive3D,
) -> Option<(Pose, JointKind)> {
    let target = JointPose::In3D {
        position: drive.position,
        rotation: drive.rotation,
    };
    let target = dim::joined_pose(target, body_stretch(world, source.other))?;
    let frame = locked_frame(world, source, own_frame, target)?;
    let relative = frame.rotation.inverse() * (target * own_frame).rotation;
    Some((frame, dim::widened(&source.joint.kind, relative)))
}
