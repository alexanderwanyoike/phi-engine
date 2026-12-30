use phi_core::{Entity, World};
use phi_scene::{physics_dimension, Body, BodyKind, CharacterBody, CollisionLayerNames, RigPart};

use super::compound_colliders::{ColliderBindings, ColliderPart};
use super::dim::rapier::dynamics::{RigidBody, RigidBodyBuilder, RigidBodyHandle, RigidBodyType};
use super::dim::rapier::geometry::ColliderHandle;
use super::dim::rapier::math::Vector;
use super::dim::{
    self, rapier_math, BodyPose, Collider, ParentSpace, RapierWorld, Rot, SingularParentTransform,
    Transform, Vect,
};
use super::teleports::Teleports;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum KinematicSync {
    Teleport,
    Move,
}

pub(crate) struct BodyInput<'a> {
    pub settings: Body,
    /// The scale is always 1. The colliders take their scale from the transform chain.
    pub world_pose: Transform,
    local: Transform,
    parent: Option<ParentSpace>,
    pub collider: Option<&'a Collider>,
    /// `RigPart::mass`, if the entity is a part of a rig.
    pub mass: Option<f32>,
    pub is_character: bool,
}

impl<'a> BodyInput<'a> {
    pub fn read(world: &'a World, entity: Entity) -> Result<Option<Self>, SingularParentTransform> {
        if physics_dimension(world, entity) != Some(dim::DIMENSION) {
            return Ok(None);
        }
        let collider = world.get_component::<Collider>(entity);
        let local = world
            .get_component::<Transform>(entity)
            .copied()
            .unwrap_or_default();
        let settings = world.get_component::<Body>(entity);
        let is_character = world.get_component::<CharacterBody>(entity).is_some();
        let mut settings = settings.copied().unwrap_or_default();
        if is_character {
            settings.kind = BodyKind::Kinematic;
        }
        let parent = ParentSpace::read(world, entity)?;
        let (position, rotation) = parent.map_or((local.position, local.rotation), |parent| {
            (
                parent.world_position(local.position),
                parent.world_rotation(local.rotation),
            )
        });
        Ok(Some(Self {
            world_pose: Transform {
                position,
                rotation,
                ..Default::default()
            },
            local,
            parent,
            settings,
            collider,
            mass: world.get_component::<RigPart>(entity).map(|part| part.mass),
            is_character,
        }))
    }
}

pub(crate) struct PhysicsBody {
    pub entity: Entity,
    pub handle: RigidBodyHandle,
    pub is_character: bool,
    settings: Body,
    world_pose: Transform,
    local: Transform,
    parent: Option<ParentSpace>,
    character_target: Option<CharacterTarget>,
    /// The kinematic body below the character after its last move.
    carrier: Option<RigidBodyHandle>,
    /// Rapier keeps the velocity of a kinematic body after an edit of its pose, until the next
    /// step.
    has_old_velocity: bool,
    /// The body changed from kinematic to dynamic after the last physics step. Rapier keeps its
    /// velocity through the change.
    is_released: bool,
    /// The body teleported after the last physics step.
    is_teleported: bool,
    /// A teleport reached the body after the last physics step. Only `end_step` clears it.
    pub teleport_since_step: bool,
    /// The world pose after the last physics step.
    stepped_pose: Transform,
    inherited_target: Option<Transform>,
    /// The transforms gave the pose after the last physics step, and not Rapier. The pose is then
    /// below the transforms of the bodies above, which can be one step before their Rapier poses.
    pub is_placed: bool,
    colliders: ColliderBindings,
}

/// What a teleport did to the world pose of a body since the last physics step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TeleportShift {
    /// The body is at a new place in the world.
    Moved,
    /// The body is where the last physics step put it.
    Stayed,
}

#[derive(Clone, Copy)]
struct CharacterTarget {
    local_position: Vect,
    local_rotation: Rot,
    world_position: Vect,
    world_rotation: Rot,
    /// The part of the move that is the motion of the platform. The platform usually makes the
    /// same motion in the next step, but not if it teleports.
    carried: Vect,
}

impl PhysicsBody {
    pub fn insert(
        entity: Entity,
        input: &BodyInput<'_>,
        parts: &[ColliderPart<'_>],
        rapier: &mut RapierWorld,
        layers: &CollisionLayerNames,
    ) -> Self {
        let mut rigid_body = RigidBodyBuilder::new(body_type(input.settings.kind))
            .pose(rapier_math::pose(input.world_pose))
            .user_data(u128::from(entity.to_u64()))
            .build();
        configure_body(&mut rigid_body, input);
        // The first collider that exists takes this mass away.
        rigid_body.set_additional_mass(1.0, true);
        let handle = rapier.insert_body(rigid_body);
        let mut colliders = ColliderBindings::default();
        colliders.sync(rapier, handle, layers, parts);
        Self {
            entity,
            handle,
            is_character: input.is_character,
            world_pose: input.world_pose,
            local: input.local,
            parent: input.parent,
            character_target: None,
            carrier: None,
            has_old_velocity: false,
            is_released: false,
            is_teleported: false,
            teleport_since_step: false,
            stepped_pose: input.world_pose,
            inherited_target: None,
            is_placed: true,
            settings: input.settings,
            colliders,
        }
    }

    pub fn sync(
        &mut self,
        input: &BodyInput<'_>,
        parts: &[ColliderPart<'_>],
        rapier: &mut RapierWorld,
        layers: &CollisionLayerNames,
        motion: KinematicSync,
        teleports: &Teleports<'_>,
    ) -> bool {
        let rigid_body = &mut rapier.bodies[self.handle];
        let changed_kind = self.settings.kind != input.settings.kind;
        if changed_kind {
            self.is_released = self.settings.kind == BodyKind::Kinematic
                && input.settings.kind == BodyKind::Dynamic;
            rigid_body.set_body_type(body_type(input.settings.kind), true);
        }
        if self.settings != input.settings {
            configure_body(rigid_body, input);
            self.settings = input.settings;
        }
        let carried = !input.is_character
            && input.settings.kind == BodyKind::Dynamic
            && teleports.takes_joined(self.entity);
        let goes_with_parent = input.is_character && teleports.takes_character(self.entity);
        // A character does not go with its parent. A body that leaves its parent in the phase of the
        // teleport was below it, so the old parent counts too.
        let reached = if input.is_character {
            teleports.has(self.entity)
        } else {
            teleports.reach(self.entity)
                || self
                    .parent
                    .is_some_and(|parent| teleports.reach(parent.entity))
        };
        self.is_teleported |= carried || reached;
        let teleport = self.is_teleported;
        let same_parent =
            self.parent.map(|parent| parent.entity) == input.parent.map(|parent| parent.entity);
        let same_role = !changed_kind && self.is_character == input.is_character;
        let local_position_changed = self.local.position != input.local.position;
        let local_rotation_changed = self.local.rotation != input.local.rotation;
        let inherited_motion = same_parent
            && same_role
            && !local_position_changed
            && !local_rotation_changed
            && self.inherited_target == Some(input.world_pose);
        if !inherited_motion {
            self.inherited_target = None;
        }
        let mut target = input.world_pose;
        if !same_role || !same_parent || input.local.position != self.known_target().local_position
        {
            self.carrier = None;
        }
        let character_target = self.character_target.take();
        let keeps_world_pose = if self.is_released {
            // Before the fixed step, a released body goes with its parent. In the step, its own
            // velocity moves it, so the motion of the parent must not move it too.
            motion == KinematicSync::Move && !teleport
        } else {
            same_role
                && ((input.settings.kind == BodyKind::Dynamic && !carried)
                    || (input.is_character && !goes_with_parent))
        };
        if goes_with_parent && same_parent {
            let place = character_target
                .filter(|goal| goal.local_position == input.local.position)
                .and_then(|goal| self.place_without_platform_motion(goal, input));
            target.position = place.unwrap_or(target.position);
        }
        if same_parent && keeps_world_pose {
            // A parent edit is not an edit of a dynamic or character body's world pose.
            target.position = character_target
                .filter(|goal| goal.local_position == input.local.position)
                .map_or(
                    if local_position_changed {
                        target.position
                    } else {
                        self.world_pose.position
                    },
                    |goal| goal.world_position,
                );
            target.rotation = character_target
                .filter(|goal| goal.local_rotation == input.local.rotation)
                .map_or(
                    if local_rotation_changed {
                        target.rotation
                    } else {
                        self.world_pose.rotation
                    },
                    |goal| goal.world_rotation,
                );
        }
        self.is_placed |= !(same_parent && keeps_world_pose)
            || changed_kind
            || local_position_changed
            || local_rotation_changed;
        if motion == KinematicSync::Move {
            self.has_old_velocity = false;
        }
        let pose_changed = changed_kind
            || (self.is_released && teleport)
            || self.world_pose.position != target.position
            || self.world_pose.rotation != target.rotation;
        if pose_changed {
            let pose = rapier_math::pose(target);
            if !changed_kind
                && input.settings.kind == BodyKind::Kinematic
                && (motion == KinematicSync::Move || inherited_motion)
                && !teleport
            {
                rigid_body.set_next_kinematic_position(pose);
            } else {
                rigid_body.set_position(pose, true);
                let keeps_velocity = self.is_released && !teleport;
                if !keeps_velocity {
                    rigid_body.set_linvel(Vector::ZERO, true);
                }
                // The lock of Rapier stops only a new turn, and not the one that the body has.
                if !keeps_velocity || input.settings.lock_rotation {
                    rigid_body.set_angvel(dim::zero_angular_velocity(), true);
                }
                self.has_old_velocity = motion == KinematicSync::Teleport;
            }
        }
        self.teleport_since_step |= teleport;
        self.world_pose = target;
        self.local = input.local;
        self.parent = input.parent;
        self.is_character = input.is_character;
        if motion == KinematicSync::Move {
            self.is_released = false;
            self.is_teleported = false;
        }

        // An inherited kinematic target can wait through a query phase before Rapier applies it.
        let pending_move = motion == KinematicSync::Move
            && rigid_body.is_kinematic()
            && rigid_body.next_position() != rigid_body.position();
        self.colliders.sync(rapier, self.handle, layers, parts) || pose_changed || pending_move
    }

    /// The world place of a character that moved and then teleports with its parent.
    fn place_without_platform_motion(
        &self,
        goal: CharacterTarget,
        input: &BodyInput<'_>,
    ) -> Option<Vect> {
        let local = self
            .parent?
            .local_position(goal.world_position - goal.carried);
        Some(input.parent?.world_position(local))
    }

    pub fn moved_in_step(&self, rapier: &RapierWorld) -> bool {
        // The compare uses the values of Phi. In 2D, an angle that becomes a cosine and a sine can
        // give other bits, so a body at rest would count as moved.
        let mut pose = self.world_pose;
        rapier_math::write_pose(&mut pose, rapier.bodies[self.handle].position());
        self.settings.kind == BodyKind::Dynamic && pose != self.world_pose
    }

    pub fn own_collider(&self) -> Option<ColliderHandle> {
        self.colliders.handle(self.entity)
    }

    /// A dynamic ancestor can change the kinematic child's target during writeback. Retain that
    /// exact target across the next phase so it is motion, not an external teleport.
    pub fn remember_inherited_motion(&mut self, world: &World) {
        self.inherited_target = None;
        if self.settings.kind != BodyKind::Kinematic || self.is_character || self.parent.is_none() {
            return;
        }
        match BodyInput::read(world, self.entity) {
            Ok(Some(input)) if input.world_pose != self.world_pose => {
                self.inherited_target = Some(input.world_pose);
            }
            Err(error) => {
                tracing::warn!(entity = ?self.entity, %error, "Cannot record inherited motion")
            }
            Ok(_) => {}
        }
    }

    pub fn teleport_shift(&self) -> Option<TeleportShift> {
        let pose = (self.world_pose.position, self.world_pose.rotation);
        let stepped = (self.stepped_pose.position, self.stepped_pose.rotation);
        match (self.teleport_since_step, pose == stepped) {
            (false, _) => None,
            (true, true) => Some(TeleportShift::Stayed),
            (true, false) => Some(TeleportShift::Moved),
        }
    }

    pub fn end_step(&mut self) {
        self.teleport_since_step = false;
        self.stepped_pose = self.world_pose;
    }

    pub fn transform(&self) -> Transform {
        self.local
    }

    pub fn is_moving(&self) -> bool {
        self.settings.kind != BodyKind::Static
    }

    pub fn needs_writeback(&self) -> bool {
        self.settings.kind == BodyKind::Dynamic || (self.is_character && self.parent.is_some())
    }

    /// Converts the script's local pose with the current parent snapshot. A position that the
    /// script did not edit keeps the physics world position, including after a prior move.
    pub fn character_world_pose(&self, position: Vect, rotation: Rot) -> (Vect, Rot) {
        let known = self.known_target();
        let world_position = if position == known.local_position {
            known.world_position
        } else {
            self.parent
                .map_or(position, |parent| parent.world_position(position))
        };
        let world_rotation = if rotation == known.local_rotation {
            known.world_rotation
        } else {
            self.parent
                .map_or(rotation, |parent| parent.world_rotation(rotation))
        };
        (world_position, world_rotation)
    }

    fn known_target(&self) -> CharacterTarget {
        self.character_target.unwrap_or(CharacterTarget {
            local_position: self.local.position,
            local_rotation: self.local.rotation,
            world_position: self.world_pose.position,
            world_rotation: self.world_pose.rotation,
            carried: Vect::ZERO,
        })
    }

    /// The platform of a character at `position`. A script that puts the character at another
    /// place takes it from its platform.
    pub fn carrier_at(&self, position: Vect) -> Option<RigidBodyHandle> {
        self.carrier
            .filter(|_| position == self.known_target().local_position)
    }

    pub fn has_old_velocity(&self) -> bool {
        self.has_old_velocity
    }

    pub fn has_moved_in_step(&self) -> bool {
        self.character_target.is_some()
    }

    /// Keeps the result of a move from the local position `start`. `carried` is the motion of the
    /// platform in this move.
    pub fn remember_character_move(
        &mut self,
        start: Vect,
        carried: Vect,
        world_position: Vect,
        world_rotation: Rot,
        local_rotation: Rot,
        carrier: Option<RigidBodyHandle>,
    ) -> Vect {
        self.carrier = carrier;
        let before = self.known_target();
        let carried_before = if before.local_position == start {
            before.carried
        } else {
            Vect::ZERO
        };
        let local_position = self.parent.map_or(world_position, |parent| {
            parent.local_position(world_position)
        });
        self.character_target = Some(CharacterTarget {
            local_position,
            local_rotation,
            world_position,
            world_rotation,
            carried: carried_before + carried,
        });
        local_position
    }

    pub fn write_pose(&mut self, rapier: &RapierWorld, world: &mut World) -> Option<BodyPose> {
        if !self.needs_writeback() {
            return None;
        }
        let body = &rapier.bodies[self.handle];
        rapier_math::write_pose(&mut self.world_pose, body.position());
        let parent = match ParentSpace::read(world, self.entity) {
            Ok(parent) => parent,
            Err(error) => {
                tracing::warn!(entity = ?self.entity, %error, "Cannot write a body pose under a singular parent");
                return None;
            }
        };
        let mut local = self.local;
        local.position = parent.map_or(self.world_pose.position, |parent| {
            parent.local_position(self.world_pose.position)
        });
        local.rotation = parent.map_or(self.world_pose.rotation, |parent| {
            parent.local_rotation(self.world_pose.rotation)
        });
        self.local = local;
        self.parent = parent;
        world.insert_component(self.entity, local);
        Some(BodyPose {
            entity: self.entity,
            position: local.position,
            rotation: local.rotation,
            linear_velocity: Vect::from_array(body.linvel().to_array()),
            angular_velocity: dim::angular_velocity(body),
        })
    }
}

pub(crate) fn body_type(kind: BodyKind) -> RigidBodyType {
    match kind {
        BodyKind::Static => RigidBodyType::Fixed,
        BodyKind::Kinematic => RigidBodyType::KinematicPositionBased,
        BodyKind::Dynamic => RigidBodyType::Dynamic,
    }
}

fn configure_body(body: &mut RigidBody, input: &BodyInput<'_>) {
    let settings = input.settings;
    body.set_linear_damping(settings.linear_damping);
    body.set_angular_damping(settings.angular_damping);
    body.set_gravity_scale(settings.gravity_scale, true);
    body.enable_ccd(settings.ccd);
    body.lock_rotations(settings.lock_rotation, true);
}
