use phi_core::{Entity, Transform3D, Vec3, World};
use phi_scene::{
    Body, BodyKind, BodyPose3D, CharacterBody, ChildOf, Collider2D, Collider3D,
    CollisionLayerNames, PhysicsTeleport3D,
};
use rapier3d::dynamics::{RigidBody, RigidBodyBuilder, RigidBodyHandle, RigidBodyType};
use rapier3d::geometry::ColliderHandle;
use rapier3d::math::Vector;
use rapier3d::pipeline::PhysicsWorld;

use crate::{collider_3d::collider, rapier_math};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum KinematicSync {
    Teleport,
    Move,
}

pub(crate) struct BodyInput<'a> {
    pub settings: Body,
    pub transform: Transform3D,
    pub collider: Option<&'a Collider3D>,
    pub teleport: bool,
    pub is_character: bool,
}

impl<'a> BodyInput<'a> {
    pub fn read(world: &'a World, entity: Entity) -> Option<Self> {
        if world.get_component::<ChildOf>(entity).is_some()
            || world.get_component::<Collider2D>(entity).is_some()
        {
            return None;
        }
        let collider = world.get_component::<Collider3D>(entity);
        let transform = world
            .get_component::<Transform3D>(entity)
            .copied()
            .or_else(|| collider.map(|_| Transform3D::default()))?;
        let settings = world.get_component::<Body>(entity);
        let is_character = world.get_component::<CharacterBody>(entity).is_some();
        if collider.is_none() && settings.is_none() && !is_character {
            return None;
        }
        let mut settings = settings.copied().unwrap_or_default();
        if is_character {
            settings.kind = BodyKind::Kinematic;
        }
        Some(Self {
            transform,
            settings,
            collider,
            teleport: world.get_component::<PhysicsTeleport3D>(entity).is_some(),
            is_character,
        })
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
    transform: Transform3D,
    collider: Option<BoundCollider>,
}

impl Body3D {
    pub fn insert(
        entity: Entity,
        input: &BodyInput<'_>,
        rapier: &mut PhysicsWorld,
        layers: &CollisionLayerNames,
    ) -> Self {
        let mut rigid_body = RigidBodyBuilder::new(body_type(input.settings.kind))
            .pose(rapier_math::pose(input.transform))
            .build();
        configure_body(&mut rigid_body, input);
        let handle = rapier.insert_body(rigid_body);
        Self {
            entity,
            handle,
            is_character: input.is_character,
            transform: input.transform,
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
        if changed_kind
            || self.transform.position != input.transform.position
            || self.transform.rotation != input.transform.rotation
        {
            let pose = rapier_math::pose(input.transform);
            if !changed_kind
                && input.settings.kind == BodyKind::Kinematic
                && motion == KinematicSync::Move
                && !input.teleport
            {
                rigid_body.set_next_kinematic_position(pose);
            } else {
                rigid_body.set_position(pose, true);
                rigid_body.set_linvel(Vector::ZERO, true);
                rigid_body.set_angvel(Vector::ZERO, true);
            }
        }
        self.transform = input.transform;
        self.is_character = input.is_character;

        if self
            .collider
            .as_ref()
            .map(|current| (&current.data, current.scale))
            != input.collider.map(|data| (data, input.transform.scale))
        {
            if let Some(old) = self.collider.take() {
                rapier.remove_collider(old.handle);
            }
            self.collider = insert_collider(rapier, self.entity, self.handle, input, layers);
        }
    }

    pub fn transform(&self) -> Transform3D {
        self.transform
    }

    pub fn is_moving(&self) -> bool {
        self.settings.kind != BodyKind::Static
    }

    pub fn write_pose(&mut self, rapier: &PhysicsWorld, world: &mut World) -> Option<BodyPose3D> {
        let body = &rapier.bodies[self.handle];
        if !body.is_dynamic() {
            return None;
        }
        rapier_math::write_pose(&mut self.transform, body.position());
        world.insert_component(self.entity, self.transform);
        Some(BodyPose3D {
            entity: self.entity,
            position: self.transform.position,
            rotation: self.transform.rotation,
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
        let scale = input.transform.scale;
        BoundCollider {
            handle: rapier.insert_collider(collider(entity, data, scale, layers), Some(parent)),
            data: data.clone(),
            scale,
        }
    })
}
