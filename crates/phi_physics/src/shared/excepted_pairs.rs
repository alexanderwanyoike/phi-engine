use std::collections::{BTreeMap, BTreeSet};

use phi_core::{Entity, World};
use phi_scene::{
    ancestors, joined_body, physics_dimension, ClothBody, CollisionExceptions, Joint, RigPart,
};

use super::body::PhysicsBody;
use super::compound_colliders::explicit_body;
use super::dim::rapier::dynamics::{RigidBody, RigidBodyHandle};
use super::dim::rapier::geometry::{ColliderHandle, SolverFlags};
use super::dim::rapier::pipeline::{ActiveHooks, PairFilterContext, PhysicsHooks};
use super::dim::{self, RapierWorld, Transform};

/// The pairs of bodies that never touch: the two bodies of each enabled joint, each part of a rig
/// and the nearest body above its model, the cloth of a model and the nearest body above it, and
/// the bodies with `CollisionExceptions`. The physics step and `moveAndSlide` read them. The
/// queries of a game and the sensors do not.
#[derive(Default)]
pub(crate) struct ExceptedPairs(BTreeSet<Pair>);

/// The entities of two bodies, as the bodies of Rapier keep them. The smaller one is first.
type Pair = [u64; 2];

fn pair(first: u64, second: u64) -> Pair {
    [first.min(second), first.max(second)]
}

impl ExceptedPairs {
    /// Gives the entities of the pairs that changed, so that the caller can wake the soft bodies
    /// of a model in them.
    pub(crate) fn sync(
        &mut self,
        world: &World,
        bodies: &BTreeMap<u32, PhysicsBody>,
        rapier: &mut RapierWorld,
    ) -> BTreeSet<u64> {
        let pairs = read_pairs(world);
        if pairs.is_empty() && self.0.is_empty() {
            return BTreeSet::new();
        }
        let handle = |&id: &u64| {
            let entity = Entity::from_u64(id);
            let body = bodies.get(&entity.index)?;
            (body.entity == entity).then_some(body.handle)
        };
        // A pair that sleeps keeps its old contacts.
        let changed: BTreeSet<u64> = pairs
            .symmetric_difference(&self.0)
            .flatten()
            .copied()
            .collect();
        for body in changed.iter().filter_map(handle) {
            if rapier.bodies[body].is_dynamic() {
                rapier.bodies[body].wake_up(true);
            }
        }
        let old: BTreeSet<_> = self.0.iter().flatten().collect();
        let new: BTreeSet<_> = pairs.iter().flatten().collect();
        for body in old.difference(&new).copied().filter_map(handle) {
            set_hooks(rapier, body, ActiveHooks::empty());
        }
        // Also for the old pairs, because a new shape makes a new collider.
        for body in new.into_iter().filter_map(handle) {
            set_hooks(rapier, body, ActiveHooks::FILTER_CONTACT_PAIRS);
        }
        self.0 = pairs;
        changed
    }

    /// The other bodies of the pairs of `entity`.
    pub(crate) fn others(&self, entity: Entity) -> impl Iterator<Item = Entity> + '_ {
        let id = entity.to_u64();
        self.0.iter().filter_map(move |&[first, second]| {
            let other = if first == id { second } else { first };
            (first == id || second == id).then(|| Entity::from_u64(other))
        })
    }
}

/// Rapier also stops the contacts of a joint, but its sweep of a fast body does not look at the
/// joints. It asks only this hook.
impl PhysicsHooks for ExceptedPairs {
    fn filter_contact_pair(&self, context: &PairFilterContext) -> Option<SolverFlags> {
        let colliders = [context.collider1, context.collider2];
        // The sweep also asks for a sensor, to find a body that crosses it in one step.
        let is_sensor = |handle: ColliderHandle| context.colliders[handle].is_sensor();
        if colliders.into_iter().any(is_sensor) {
            return Some(SolverFlags::default());
        }
        let id = |body: Option<RigidBodyHandle>| {
            let body: &RigidBody = context.bodies.get(body?)?;
            Some(body.user_data as u64)
        };
        let is_excepted = id(context.rigid_body1)
            .zip(id(context.rigid_body2))
            .is_some_and(|(first, second)| self.0.contains(&pair(first, second)));
        (!is_excepted).then(SolverFlags::default)
    }
}

fn read_pairs(world: &World) -> BTreeSet<Pair> {
    let joints = world.query::<Joint>().into_iter();
    let joined = joints.filter_map(|(entity, joint)| {
        let is_here = physics_dimension(world, entity) == Some(dim::DIMENSION)
            && explicit_body(world, entity);
        let other = (joint.enabled && is_here).then(|| joined_body(world, entity))??;
        Some(pair(entity.to_u64(), other.to_u64()))
    });
    // Each sync reads the body above the model, so a script can move the model below another body.
    let parts = world.query::<RigPart>().into_iter();
    let carried = parts.filter_map(|(entity, part)| {
        if physics_dimension(world, entity) != Some(dim::DIMENSION) || !explicit_body(world, entity)
        {
            return None;
        }
        Some(pair(entity.to_u64(), carrier(world, part.model)?.to_u64()))
    });
    // The soft bodies of cloth have the model root as the entity of their bodies.
    let cloth = world.query::<ClothBody>().into_iter();
    let carried_cloth =
        cloth.filter_map(|(model, _)| Some(pair(model.to_u64(), carrier(world, model)?.to_u64())));
    let lists = world.query::<CollisionExceptions>().into_iter();
    let listed = lists.flat_map(|(entity, exceptions)| {
        let others = exceptions.0.iter();
        others.map(move |other| pair(entity.to_u64(), other.to_u64()))
    });
    joined
        .chain(carried)
        .chain(carried_cloth)
        .chain(listed)
        .collect()
}

/// The nearest body or character body above `model`. The model root has no physics, so
/// `joined_body` cannot start at it.
fn carrier(world: &World, model: Entity) -> Option<Entity> {
    ancestors(world, model)
        .take_while(|&above| world.get_component::<Transform>(above).is_some())
        .find(|&above| explicit_body(world, above))
        .filter(|&above| physics_dimension(world, above) == Some(dim::DIMENSION))
}

fn set_hooks(rapier: &mut RapierWorld, body: RigidBodyHandle, hooks: ActiveHooks) {
    for &collider in rapier.bodies[body].colliders() {
        // A mutable access marks the collider as changed.
        if rapier.colliders[collider].active_hooks() != hooks {
            rapier.colliders[collider].set_active_hooks(hooks);
        }
    }
}
