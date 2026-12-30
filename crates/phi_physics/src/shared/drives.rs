use std::collections::BTreeMap;

use phi_core::{Entity, Vec3, World};
use phi_scene::{physics_dimension, DriveSpace, JointDrive3D, JointPose};

use super::body::PhysicsBody;
use super::dim::rapier::dynamics::{ImpulseJointHandle, RigidBodyBuilder, RigidBodyHandle};
use super::dim::rapier::math::Pose;
use super::dim::{self, body_stretch, rapier_math, RapierWorld, Vect};

/// The second Rapier joint of each dynamic body with a `JointDrive3D`. A drive in the world pulls
/// toward a hidden kinematic body with no collider, which follows the pose of the drive.
#[derive(Default)]
pub(crate) struct Drives {
    made: BTreeMap<u32, MadeDrive>,
}

struct MadeDrive {
    entity: Entity,
    /// The joined body, or `None` for a drive in the world.
    other: Option<RigidBodyHandle>,
    handle: ImpulseJointHandle,
    hidden: Option<RigidBodyHandle>,
    drive: JointDrive3D,
    motors: Motors,
    /// The `Chain::key` of the carried mass in `motors`.
    chain: Vec<u32>,
}

/// What the motors of a drive pull with, as Rapier has them.
#[derive(Clone, Copy)]
pub(super) struct Motors {
    pub(super) frame1: Pose,
    pub(super) frequency: f32,
    pub(super) carried: Carried,
    /// The turn speed of the drive pose in the axes of `frame1`. With it, a moving clip gives no
    /// lag, and a still clip gives 0.
    pub(super) spin: Vec3,
    /// The target of the linear motors in the axes of `frame1`.
    pub(super) lift: Vec3,
}

/// The mass of the driven part and of each driven part below it, and the largest principal value
/// of their inertia around the joint of the part.
#[derive(Clone, Copy, Default)]
pub(super) struct Carried {
    pub(super) mass: f32,
    pub(super) inertia: f32,
}

/// The values of this step that the motors use.
#[derive(Clone, Copy)]
pub(crate) struct ThisStep {
    pub(crate) dt: f32,
    pub(crate) gravity: Vect,
}

struct WantedDrive {
    entity: Entity,
    own: RigidBodyHandle,
    other: Option<(Entity, RigidBodyHandle)>,
    drive: JointDrive3D,
}

impl Drives {
    pub(crate) fn sync(
        &mut self,
        world: &World,
        bodies: &BTreeMap<u32, PhysicsBody>,
        rapier: &mut RapierWorld,
        step: ThisStep,
    ) {
        let wanted = wanted_drives(world, bodies, rapier);
        self.made.retain(|index, made| {
            let keep = rapier.impulse_joints.contains(made.handle)
                && wanted.get(index).is_some_and(|wanted| {
                    wanted.entity == made.entity && wanted.other.map(|(_, body)| body) == made.other
                });
            if !keep {
                made.remove(rapier);
            }
            keep
        });
        let drive_joints: Vec<_> = self.made.values().map(|made| made.handle).collect();
        let mut clip_poses = ClipPoses::default();
        for (&index, wanted_drive) in &wanted {
            let chain = Chain::of(wanted_drive, &wanted, &drive_joints, rapier);
            // The carried mass comes from the poses of one moment. New values in each step, or
            // for each new drive of another rig, would change the bits of the motors, and the rig
            // would never sleep.
            let kept = self.made.get(&index).filter(|made| made.chain == chain.key);
            let carried = match kept {
                Some(made) => made.motors.carried,
                None => dim::carried(rapier, &chain.parts, chain.own_frame),
            };
            let weight = wanted_drive
                .other
                .filter(|_| wanted_drive.drive.holds_weight)
                .and_then(|_| {
                    chain
                        .drives
                        .iter()
                        .zip(&chain.parts)
                        .map(|(&drive, &part)| {
                            Some((part, clip_poses.of(drive, world, &wanted, rapier)?))
                        })
                        .collect::<Option<Vec<_>>>()
                })
                .map_or(Pose::IDENTITY, |parts| {
                    dim::weight_turn(
                        rapier,
                        &parts,
                        chain.own_frame,
                        carried,
                        wanted_drive.drive.frequency,
                        step.gravity,
                    )
                });
            let load = Load {
                carried,
                chain: chain.key,
                weight,
            };
            match self.made.get_mut(&index) {
                Some(made) => made.update(world, wanted_drive, load, step, rapier),
                None => {
                    if let Some(made) = MadeDrive::new(world, wanted_drive, load, step, rapier) {
                        self.made.insert(index, made);
                    }
                }
            }
        }
    }

    pub(crate) fn hidden_bodies(&self) -> impl Iterator<Item = RigidBodyHandle> + '_ {
        self.made.values().filter_map(|made| made.hidden)
    }
}

/// The carried mass of a drive, the key of its chain, and the turn of its target that holds the
/// weight of the chain.
struct Load {
    carried: Carried,
    chain: Vec<u32>,
    weight: Pose,
}

/// The world pose of each driven part in the clip, from the drive poses up to a drive in the
/// world or to a kinematic or fixed part with no drive. A hit or a sag does not change it, and a
/// still clip gives the same bits in each step, so the rig can sleep.
#[derive(Default)]
struct ClipPoses(BTreeMap<u32, Option<Pose>>);

impl ClipPoses {
    fn of(
        &mut self,
        index: u32,
        world: &World,
        wanted: &BTreeMap<u32, WantedDrive>,
        rapier: &RapierWorld,
    ) -> Option<Pose> {
        if let Some(&pose) = self.0.get(&index) {
            return pose;
        }
        let drive = wanted.get(&index)?;
        let pose = match drive.other {
            None => dim::world_pose(&drive.drive),
            Some((other, body)) => {
                let above = match wanted.get(&other.index).filter(|above| above.own == body) {
                    Some(_) => self.of(other.index, world, wanted, rapier),
                    // A dynamic body above with no drive has no clip pose, only the pose of
                    // the simulation, which a hit moves.
                    None => {
                        let body = &rapier.bodies[body];
                        // A kinematic body has the clip pose of this step as its next pose.
                        if body.is_kinematic() {
                            Some(*body.next_position())
                        } else {
                            (!body.is_dynamic()).then(|| *body.position())
                        }
                    }
                };
                above
                    .zip(pose_in_joined_body(world, other, &drive.drive))
                    .map(|(above, own)| above * own)
            }
        };
        self.0.insert(index, pose);
        pose
    }
}

/// The driven part and each part below it, and the frame of the joint of the part. The parts
/// below a part are the parts with a drive joined to it, and the parts below those.
struct Chain {
    parts: Vec<RigidBodyHandle>,
    /// The index of the drive of each part in `parts`.
    drives: Vec<u32>,
    own_frame: Pose,
    /// The handles and the own mass of the parts, and the frame, as bits. The carried mass
    /// changes only with these.
    key: Vec<u32>,
}

impl Chain {
    fn of(
        drive: &WantedDrive,
        wanted: &BTreeMap<u32, WantedDrive>,
        drive_joints: &[ImpulseJointHandle],
        rapier: &RapierWorld,
    ) -> Self {
        let joined = |above: RigidBodyHandle| {
            let below = wanted
                .iter()
                .filter(move |(_, below)| below.other.is_some_and(|(_, other)| other == above));
            below.map(|(&index, below)| (below.own, index))
        };
        let mut parts = vec![drive.own];
        let mut drives = vec![drive.entity.index];
        let mut next = 0;
        while let Some(&above) = parts.get(next) {
            let below: Vec<_> = joined(above)
                .filter(|(own, _)| !parts.contains(own))
                .collect();
            for (own, index) in below {
                parts.push(own);
                drives.push(index);
            }
            next += 1;
        }
        let own_frame = own_joint_frame(drive, drive_joints, rapier);
        let mut key = rapier_math::pose_bits(own_frame).to_vec();
        for &part in &parts {
            let (index, generation) = part.into_raw_parts();
            key.extend([index, generation]);
            key.extend(dim::own_mass_bits(&rapier.bodies[part]));
        }
        Self {
            parts,
            drives,
            own_frame,
            key,
        }
    }
}

/// The frame on the part of its joint that is not a drive, or the origin of the part for a drive
/// in the world.
fn own_joint_frame(
    drive: &WantedDrive,
    drive_joints: &[ImpulseJointHandle],
    rapier: &RapierWorld,
) -> Pose {
    let Some((_, other)) = drive.other else {
        return Pose::IDENTITY;
    };
    let joints = rapier.impulse_joints.joints_between(other, drive.own);
    let joint = joints
        .into_iter()
        .find(|(handle, _)| !drive_joints.contains(handle));
    joint.map_or(Pose::IDENTITY, |(_, joint)| {
        if joint.body2() == drive.own {
            joint.data.local_frame2
        } else {
            joint.data.local_frame1
        }
    })
}

fn wanted_drives(
    world: &World,
    bodies: &BTreeMap<u32, PhysicsBody>,
    rapier: &RapierWorld,
) -> BTreeMap<u32, WantedDrive> {
    let handle = |entity: Entity| {
        let body = bodies.get(&entity.index)?;
        (body.entity == entity).then_some(body.handle)
    };
    world
        .query::<JointDrive3D>()
        .into_iter()
        .filter(|&(entity, _)| physics_dimension(world, entity) == Some(dim::DIMENSION))
        .filter_map(|(entity, drive)| {
            let own = handle(entity).filter(|&own| rapier.bodies[own].is_dynamic())?;
            let other = match DriveSpace::of(world, entity)? {
                DriveSpace::Joined(other) => Some((other, handle(other)?)),
                DriveSpace::World => None,
            };
            let wanted = WantedDrive {
                entity,
                own,
                other,
                drive: *drive,
            };
            Some((entity.index, wanted))
        })
        .collect()
}

impl MadeDrive {
    fn new(
        world: &World,
        wanted: &WantedDrive,
        load: Load,
        step: ThisStep,
        rapier: &mut RapierWorld,
    ) -> Option<Self> {
        let motors = motors(world, wanted, &load, step)?;
        let data = dim::drive_joint(&motors, wanted.other.is_none())?;
        let (other, hidden) = match wanted.other {
            Some((_, other)) => (other, None),
            None => {
                // The hidden body moves from the part to the drive pose in this step. For a part
                // that follows its clip, as at a start, that is the speed of the part, so the
                // damping does not stop it.
                let mut hidden = RigidBodyBuilder::kinematic_position_based()
                    .pose(*rapier.bodies[wanted.own].position())
                    .build();
                hidden.set_next_kinematic_position(dim::world_pose(&wanted.drive)?);
                let hidden = rapier.insert_body(hidden);
                (hidden, Some(hidden))
            }
        };
        Some(Self {
            entity: wanted.entity,
            other: wanted.other.map(|(_, body)| body),
            handle: rapier.insert_impulse_joint(other, wanted.own, data),
            hidden,
            drive: wanted.drive,
            motors,
            chain: load.chain,
        })
    }

    fn update(
        &mut self,
        world: &World,
        wanted: &WantedDrive,
        load: Load,
        step: ThisStep,
        rapier: &mut RapierWorld,
    ) {
        if let Some(hidden) = self.hidden {
            let poses = dim::world_pose(&self.drive).zip(dim::world_pose(&wanted.drive));
            if let Some((_, new)) = poses.filter(|&(old, new)| !same_pose_bits(old, new)) {
                rapier.bodies[hidden].set_next_kinematic_position(new);
            }
        }
        self.drive = wanted.drive;
        let motors = motors(world, wanted, &load, step);
        self.chain = load.chain;
        let Some(mut motors) = motors else {
            return;
        };
        // The hidden body of a drive in the world has the speed of its moves already.
        if self.hidden.is_none() && !same_pose_bits(self.motors.frame1, motors.frame1) {
            motors.spin = dim::drive_spin(self.motors.frame1, motors.frame1, step.dt);
        }
        if same_motor_bits(&self.motors, &motors) {
            return;
        }
        let joint = rapier.impulse_joints.get_mut(self.handle, true);
        let data = dim::drive_joint(&motors, self.hidden.is_some());
        if let (Some(joint), Some(data)) = (joint, data) {
            joint.data = data;
        }
        self.motors = motors;
    }

    fn remove(&self, rapier: &mut RapierWorld) {
        rapier.remove_impulse_joint(self.handle);
        if let Some(hidden) = self.hidden {
            rapier.remove_body(hidden);
        }
    }
}

/// The motors of a drive with no turn speed. The target of a joined drive turns by `load.weight`
/// from the drive pose. A drive in the world has its lift and no turn, because it stands in for
/// the floor, and the floor carries the legs.
fn motors(world: &World, wanted: &WantedDrive, load: &Load, step: ThisStep) -> Option<Motors> {
    let (frame1, lift) = match wanted.other {
        Some((other, _)) => (
            pose_in_joined_body(world, other, &wanted.drive)? * load.weight,
            Vec3::ZERO,
        ),
        None => (Pose::IDENTITY, dim::drive_lift(&wanted.drive, step.gravity)),
    };
    Some(Motors {
        frame1,
        frequency: wanted.drive.frequency,
        carried: load.carried,
        spin: Vec3::ZERO,
        lift,
    })
}

/// The pose of a drive in the joined body `other`, which has no scale in Rapier.
pub(super) fn pose_in_joined_body(
    world: &World,
    other: Entity,
    drive: &JointDrive3D,
) -> Option<Pose> {
    let pose = JointPose::In3D {
        position: drive.position,
        rotation: drive.rotation,
    };
    dim::joined_pose(pose, body_stretch(world, other))
}

fn same_motor_bits(old: &Motors, new: &Motors) -> bool {
    let bits = |motors: &Motors| {
        let numbers = [
            motors.frequency,
            motors.carried.mass,
            motors.carried.inertia,
        ];
        let turn_and_lift = [motors.spin.to_array(), motors.lift.to_array()];
        (
            numbers.map(f32::to_bits),
            turn_and_lift.map(|three| three.map(f32::to_bits)),
        )
    };
    same_pose_bits(old.frame1, new.frame1) && bits(old) == bits(new)
}

/// Rapier wakes the sleeping bodies of a joint after each `get_mut`, and a kinematic body for each
/// next position. So a pose with the same bits must not reach Rapier, and a powered rig with a
/// still clip can sleep.
pub(super) fn same_pose_bits(old: Pose, new: Pose) -> bool {
    rapier_math::pose_bits(old) == rapier_math::pose_bits(new)
}
