use phi_core::{Entity, Quat, Transform3D, Vec3, World};
use phi_scene::{
    Body, BodyKind, BodyPose3D, CharacterBody, Collider2D, Collider3D, CollisionLayerNames,
    PhysicsTeleport3D, SingularParentTransform3D,
};
use rapier3d::dynamics::{RigidBody, RigidBodyBuilder, RigidBodyHandle, RigidBodyType};
use rapier3d::geometry::ColliderHandle;
use rapier3d::math::Vector;
use rapier3d::pipeline::PhysicsWorld;

use crate::{collider_3d::collider, parent_space_3d::ParentSpace3D, rapier_math};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum KinematicSync {
    Teleport,
    Move,
}

pub(crate) struct BodyInput<'a> {
    pub settings: Body,
    pub world_transform: Transform3D,
    local: Transform3D,
    parent: Option<ParentSpace3D>,
    pub collider: Option<&'a Collider3D>,
    pub teleport: bool,
    pub is_character: bool,
}

impl<'a> BodyInput<'a> {
    pub fn read(
        world: &'a World,
        entity: Entity,
    ) -> Result<Option<Self>, SingularParentTransform3D> {
        if world.get_component::<Collider2D>(entity).is_some() {
            return Ok(None);
        }
        let collider = world.get_component::<Collider3D>(entity);
        let Some(local) = world
            .get_component::<Transform3D>(entity)
            .copied()
            .or_else(|| collider.map(|_| Transform3D::default()))
        else {
            return Ok(None);
        };
        let settings = world.get_component::<Body>(entity);
        let is_character = world.get_component::<CharacterBody>(entity).is_some();
        if collider.is_none() && settings.is_none() && !is_character {
            return Ok(None);
        }
        let mut settings = settings.copied().unwrap_or_default();
        if is_character {
            settings.kind = BodyKind::Kinematic;
        }
        let parent = ParentSpace3D::read(world, entity)?;
        let world_transform = parent.map_or(local, |parent| parent.to_world(local));
        Ok(Some(Self {
            world_transform,
            local,
            parent,
            settings,
            collider,
            teleport: world.get_component::<PhysicsTeleport3D>(entity).is_some(),
            is_character,
        }))
    }
}

struct BoundCollider {
    handle: ColliderHandle,
    data: Collider3D,
    scale: Vec3,
}

pub(crate) struct Body3D {
    pub entity: Entity,
    pub handle: RigidBodyHandle,
    pub is_character: bool,
    settings: Body,
    world_transform: Transform3D,
    local: Transform3D,
    parent: Option<ParentSpace3D>,
    character_target: Option<CharacterTarget>,
    inherited_target: Option<Transform3D>,
    collider: Option<BoundCollider>,
}

#[derive(Clone, Copy)]
struct CharacterTarget {
    local_position: Vec3,
    local_rotation: Quat,
    world_position: Vec3,
    world_rotation: Quat,
}

impl Body3D {
    pub fn insert(
        entity: Entity,
        input: &BodyInput<'_>,
        rapier: &mut PhysicsWorld,
        layers: &CollisionLayerNames,
    ) -> Self {
        let mut rigid_body = RigidBodyBuilder::new(body_type(input.settings.kind))
            .pose(rapier_math::pose(input.world_transform))
            .build();
        configure_body(&mut rigid_body, input);
        let handle = rapier.insert_body(rigid_body);
        Self {
            entity,
            handle,
            is_character: input.is_character,
            world_transform: input.world_transform,
            local: input.local,
            parent: input.parent,
            character_target: None,
            inherited_target: None,
            settings: input.settings,
            collider: insert_collider(rapier, entity, handle, input, layers),
        }
    }

    pub fn sync(
        &mut self,
        input: &BodyInput<'_>,
        rapier: &mut PhysicsWorld,
        layers: &CollisionLayerNames,
        motion: KinematicSync,
    ) {
        let rigid_body = &mut rapier.bodies[self.handle];
        let changed_kind = self.settings.kind != input.settings.kind;
        if changed_kind {
            rigid_body.set_body_type(body_type(input.settings.kind), true);
        }
        if self.settings != input.settings || self.collider.is_some() != input.collider.is_some() {
            configure_body(rigid_body, input);
            self.settings = input.settings;
        }
        let same_parent =
            self.parent.map(|parent| parent.entity) == input.parent.map(|parent| parent.entity);
        let same_role = !changed_kind && self.is_character == input.is_character;
        let local_position_changed = self.local.position != input.local.position;
        let local_rotation_changed = self.local.rotation != input.local.rotation;
        let inherited_motion = same_parent
            && same_role
            && !local_position_changed
            && !local_rotation_changed
            && self.inherited_target == Some(input.world_transform);
        if !inherited_motion {
            self.inherited_target = None;
        }
        let mut target = input.world_transform;
        let character_target = self.character_target.take();
        if same_role
            && same_parent
            && (input.settings.kind == BodyKind::Dynamic || input.is_character)
        {
            // A parent edit is not an edit of a dynamic or character body's world pose.
            target.position = character_target
                .filter(|goal| goal.local_position == input.local.position)
                .map_or(
                    if local_position_changed {
                        target.position
                    } else {
                        self.world_transform.position
                    },
                    |goal| goal.world_position,
                );
            target.rotation = character_target
                .filter(|goal| goal.local_rotation == input.local.rotation)
                .map_or(
                    if local_rotation_changed {
                        target.rotation
                    } else {
                        self.world_transform.rotation
                    },
                    |goal| goal.world_rotation,
                );
        }
        if changed_kind
            || self.world_transform.position != target.position
            || self.world_transform.rotation != target.rotation
        {
            let pose = rapier_math::pose(target);
            if !changed_kind
                && input.settings.kind == BodyKind::Kinematic
                && (motion == KinematicSync::Move || inherited_motion)
                && !input.teleport
            {
                rigid_body.set_next_kinematic_position(pose);
            } else {
                rigid_body.set_position(pose, true);
                rigid_body.set_linvel(Vector::ZERO, true);
                rigid_body.set_angvel(Vector::ZERO, true);
            }
        }
        self.world_transform = target;
        self.local = input.local;
        self.parent = input.parent;
        self.is_character = input.is_character;

        if self
            .collider
            .as_ref()
            .map(|current| (&current.data, current.scale))
            != input
                .collider
                .map(|data| (data, input.world_transform.scale))
        {
            if let Some(old) = self.collider.take() {
                rapier.remove_collider(old.handle);
            }
            self.collider = insert_collider(rapier, self.entity, self.handle, input, layers);
        }
    }

    /// A dynamic ancestor can change the kinematic child's target during writeback. Retain that
    /// exact target across the next phase so it is motion, not an external teleport.
    pub fn remember_inherited_motion(&mut self, world: &World) {
        self.inherited_target = None;
        if self.settings.kind != BodyKind::Kinematic || self.is_character || self.parent.is_none() {
            return;
        }
        match BodyInput::read(world, self.entity) {
            Ok(Some(input)) if input.world_transform != self.world_transform => {
                self.inherited_target = Some(input.world_transform);
            }
            Err(error) => {
                tracing::warn!(entity = ?self.entity, %error, "Cannot record inherited motion")
            }
            Ok(_) => {}
        }
    }

    pub fn transform(&self) -> Transform3D {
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
    pub fn character_world_pose(&self, position: Vec3, rotation: Quat) -> (Vec3, Quat) {
        let known = self.character_target.unwrap_or(CharacterTarget {
            local_position: self.local.position,
            local_rotation: self.local.rotation,
            world_position: self.world_transform.position,
            world_rotation: self.world_transform.rotation,
        });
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

    pub fn remember_character_move(
        &mut self,
        world_position: Vec3,
        world_rotation: Quat,
        local_rotation: Quat,
    ) -> Vec3 {
        let local_position = self.parent.map_or(world_position, |parent| {
            parent.local_position(world_position)
        });
        self.character_target = Some(CharacterTarget {
            local_position,
            local_rotation,
            world_position,
            world_rotation,
        });
        local_position
    }

    pub fn write_pose(&mut self, rapier: &PhysicsWorld, world: &mut World) -> Option<BodyPose3D> {
        if !self.needs_writeback() {
            return None;
        }
        let body = &rapier.bodies[self.handle];
        rapier_math::write_pose(&mut self.world_transform, body.position());
        let parent = match ParentSpace3D::read(world, self.entity) {
            Ok(parent) => parent,
            Err(error) => {
                tracing::warn!(entity = ?self.entity, %error, "Cannot write a body pose under a singular parent");
                return None;
            }
        };
        let mut local = self.local;
        local.position = parent.map_or(self.world_transform.position, |parent| {
            parent.local_position(self.world_transform.position)
        });
        local.rotation = parent.map_or(self.world_transform.rotation, |parent| {
            parent.local_rotation(self.world_transform.rotation)
        });
        self.local = local;
        self.parent = parent;
        world.insert_component(self.entity, local);
        Some(BodyPose3D {
            entity: self.entity,
            position: local.position,
            rotation: local.rotation,
            linear_velocity: Vec3::from_array(body.linvel().to_array()),
            angular_velocity: Vec3::from_array(body.angvel().to_array()),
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
    // Rapier gets mass from the collider. A body with no collider still needs mass to fall.
    body.set_additional_mass(if input.collider.is_none() { 1.0 } else { 0.0 }, true);
}

fn insert_collider(
    rapier: &mut PhysicsWorld,
    entity: Entity,
    parent: RigidBodyHandle,
    input: &BodyInput<'_>,
    layers: &CollisionLayerNames,
) -> Option<BoundCollider> {
    input.collider.map(|data| {
        let scale = input.world_transform.scale;
        BoundCollider {
            handle: rapier.insert_collider(collider(entity, data, scale, layers), Some(parent)),
            data: data.clone(),
            scale,
        }
    })
}
