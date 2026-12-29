use std::collections::BTreeMap;

use phi_core::{Entity, World};
use phi_scene::{joined_body, physics_dimension, Joint, JointDrive3D, JointPose};

use super::body::PhysicsBody;
use super::dim::rapier::dynamics::{ImpulseJointHandle, RigidBodyBuilder, RigidBodyHandle};
use super::dim::rapier::math::Pose;
use super::dim::{self, body_stretch, rapier_math, RapierWorld};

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
        for (index, wanted) in wanted {
            match self.made.get_mut(&index) {
                Some(made) => made.update(world, &wanted, rapier),
                None => {
                    if let Some(made) = MadeDrive::new(world, &wanted, rapier) {
                        self.made.insert(index, made);
                    }
                }
            }
        }
    }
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
            let other = match world.get_component::<Joint>(entity) {
                Some(joint) if joint.enabled => {
                    let other = joined_body(world, entity)?;
                    Some((other, handle(other)?))
                }
                _ => None,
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
    fn new(world: &World, wanted: &WantedDrive, rapier: &mut RapierWorld) -> Option<Self> {
        let (other, hidden) = match wanted.other {
            Some((_, other)) => (other, None),
            None => {
                let hidden = RigidBodyBuilder::kinematic_position_based()
                    .pose(dim::world_pose(&wanted.drive)?)
                    .build();
                let hidden = rapier.insert_body(hidden);
                (hidden, Some(hidden))
            }
        };
        let Some(data) = joint_data(world, wanted) else {
            if let Some(hidden) = hidden {
                rapier.remove_body(hidden);
            }
            return None;
        };
        Some(Self {
            entity: wanted.entity,
            other: wanted.other.map(|(_, body)| body),
            handle: rapier.insert_impulse_joint(other, wanted.own, data),
            hidden,
            drive: wanted.drive,
        })
    }

    fn update(&mut self, world: &World, wanted: &WantedDrive, rapier: &mut RapierWorld) {
        if same_bits(&self.drive, &wanted.drive) {
            return;
        }
        let moved_only = self.drive.frequency.to_bits() == wanted.drive.frequency.to_bits();
        match self.hidden {
            Some(hidden) => {
                if let Some(pose) = dim::world_pose(&wanted.drive) {
                    rapier.bodies[hidden].set_next_kinematic_position(pose);
                }
                if !moved_only {
                    self.set_data(world, wanted, rapier);
                }
            }
            None => self.set_data(world, wanted, rapier),
        }
        self.drive = wanted.drive;
    }

    fn set_data(&self, world: &World, wanted: &WantedDrive, rapier: &mut RapierWorld) {
        let joint = rapier.impulse_joints.get_mut(self.handle, true);
        if let (Some(joint), Some(data)) = (joint, joint_data(world, wanted)) {
            joint.data = data;
        }
    }

    fn remove(&self, rapier: &mut RapierWorld) {
        rapier.remove_impulse_joint(self.handle);
        if let Some(hidden) = self.hidden {
            rapier.remove_body(hidden);
        }
    }
}

fn joint_data(world: &World, wanted: &WantedDrive) -> Option<dim::rapier::dynamics::GenericJoint> {
    let drive = &wanted.drive;
    let frame1 = match wanted.other {
        Some((other, _)) => pose_in_joined_body(world, other, drive)?,
        None => Pose::IDENTITY,
    };
    dim::drive_joint(frame1, drive.frequency, wanted.other.is_none())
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

fn same_bits(old: &JointDrive3D, new: &JointDrive3D) -> bool {
    let poses = dim::world_pose(old).zip(dim::world_pose(new));
    poses.is_none_or(|(old, new)| same_pose_bits(old, new))
        && old.frequency.to_bits() == new.frequency.to_bits()
}

/// Rapier wakes the sleeping bodies of a joint after each `get_mut`, and a kinematic body for each
/// next position. So a pose with the same bits must not reach Rapier, and a powered rig with a
/// still clip can sleep.
pub(super) fn same_pose_bits(old: Pose, new: Pose) -> bool {
    rapier_math::pose_bits(old) == rapier_math::pose_bits(new)
}
