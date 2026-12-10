use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use crate::entity::Entity;
use crate::math::Time;

/// Fast identity hasher for `TypeId` (which is already a compiler-generated hash).
#[derive(Default)]
struct TypeIdHasher(u64);

impl Hasher for TypeIdHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }

    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        // Fallback for non-u64 writes (e.g., 128-bit TypeId on newer rustc).
        let mut h = self.0;
        for chunk in bytes.chunks(8) {
            let mut buf = [0u8; 8];
            buf[..chunk.len()].copy_from_slice(chunk);
            h = h.wrapping_mul(0x517cc1b727220a95) ^ u64::from_ne_bytes(buf);
        }
        self.0 = h;
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0 = self.0.wrapping_mul(0x517cc1b727220a95) ^ i;
    }
}

type TypeIdMap<V> = HashMap<TypeId, V, BuildHasherDefault<TypeIdHasher>>;

const EMPTY_SLOT: u32 = u32::MAX;

trait AnyComponentStore {
    fn remove_entity(&mut self, entity: Entity, tick: u64);
    fn last_changed(&self) -> u64;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Cache-friendly sparse-set component storage: O(1) array-indexed lookup by `entity.index`,
/// dense contiguous iteration, and per-type change tick tracking.
struct SparseSet<T: 'static> {
    sparse: Vec<u32>,
    dense_entities: Vec<Entity>,
    dense_data: Vec<T>,
    last_changed: u64,
}

impl<T: 'static> Default for SparseSet<T> {
    fn default() -> Self {
        Self {
            sparse: Vec::new(),
            dense_entities: Vec::new(),
            dense_data: Vec::new(),
            last_changed: 0,
        }
    }
}

impl<T: 'static> SparseSet<T> {
    #[inline]
    fn insert(&mut self, entity: Entity, component: T, tick: u64) {
        let idx = entity.index as usize;
        if idx >= self.sparse.len() {
            self.sparse.resize(idx + 1, EMPTY_SLOT);
        }
        let slot = self.sparse[idx];
        if slot != EMPTY_SLOT {
            let dense_idx = slot as usize;
            self.dense_entities[dense_idx] = entity;
            self.dense_data[dense_idx] = component;
        } else {
            let dense_idx = self.dense_data.len() as u32;
            self.sparse[idx] = dense_idx;
            self.dense_entities.push(entity);
            self.dense_data.push(component);
        }
        self.last_changed = tick;
    }

    #[inline]
    fn get(&self, entity: Entity) -> Option<&T> {
        let slot = *self.sparse.get(entity.index as usize)?;
        if slot == EMPTY_SLOT {
            return None;
        }
        let dense_idx = slot as usize;
        if self.dense_entities[dense_idx] == entity {
            Some(&self.dense_data[dense_idx])
        } else {
            None
        }
    }

    #[inline]
    fn get_mut(&mut self, entity: Entity, tick: u64) -> Option<&mut T> {
        let slot = *self.sparse.get(entity.index as usize)?;
        if slot == EMPTY_SLOT {
            return None;
        }
        let dense_idx = slot as usize;
        if self.dense_entities[dense_idx] == entity {
            self.last_changed = tick;
            Some(&mut self.dense_data[dense_idx])
        } else {
            None
        }
    }

    #[inline]
    fn remove(&mut self, entity: Entity, tick: u64) -> Option<T> {
        let idx = entity.index as usize;
        let slot = *self.sparse.get(idx)?;
        if slot == EMPTY_SLOT {
            return None;
        }
        let dense_idx = slot as usize;
        if self.dense_entities[dense_idx] != entity {
            return None;
        }
        self.sparse[idx] = EMPTY_SLOT;
        let last_idx = self.dense_data.len() - 1;
        if dense_idx != last_idx {
            let moved_entity = self.dense_entities[last_idx];
            self.sparse[moved_entity.index as usize] = dense_idx as u32;
        }
        self.dense_entities.swap_remove(dense_idx);
        let removed = self.dense_data.swap_remove(dense_idx);
        self.last_changed = tick;
        Some(removed)
    }
}

impl<T: 'static> AnyComponentStore for SparseSet<T> {
    #[inline]
    fn remove_entity(&mut self, entity: Entity, tick: u64) {
        let _ = self.remove(entity, tick);
    }

    #[inline]
    fn last_changed(&self) -> u64 {
        self.last_changed
    }

    #[inline]
    fn as_any(&self) -> &dyn Any {
        self
    }

    #[inline]
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

trait AnyEventQueue {
    fn clear(&mut self);
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

struct EventQueue<E: 'static> {
    items: Vec<E>,
}

impl<E: 'static> Default for EventQueue<E> {
    fn default() -> Self {
        Self { items: Vec::new() }
    }
}

impl<E: 'static> AnyEventQueue for EventQueue<E> {
    fn clear(&mut self) {
        self.items.clear();
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Minimalistic ECS World storing entities, typed components, singleton resources, and frame events.
pub struct World {
    generations: Vec<u32>,
    alive: Vec<bool>,
    free_list: Vec<u32>,
    live_count: usize,
    spawn_count: u64,
    despawn_count: u64,
    change_tick: u64,
    components: TypeIdMap<Box<dyn AnyComponentStore>>,
    resources: TypeIdMap<Box<dyn Any>>,
    events: TypeIdMap<Box<dyn AnyEventQueue>>,
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

impl World {
    pub fn new() -> Self {
        let mut world = Self {
            generations: Vec::new(),
            alive: Vec::new(),
            free_list: Vec::new(),
            live_count: 0,
            spawn_count: 0,
            despawn_count: 0,
            change_tick: 1,
            components: TypeIdMap::default(),
            resources: TypeIdMap::default(),
            events: TypeIdMap::default(),
        };
        world.insert_resource(Time::default());
        world
    }

    #[inline]
    fn next_tick(&mut self) -> u64 {
        self.change_tick = self.change_tick.wrapping_add(1).max(1);
        self.change_tick
    }

    /// Monotonic count of entities spawned in this world.
    #[inline]
    pub fn spawn_count(&self) -> u64 {
        self.spawn_count
    }

    /// Monotonic count of entities despawned in this world.
    #[inline]
    pub fn despawn_count(&self) -> u64 {
        self.despawn_count
    }

    /// Last mutation tick for component type `T` (0 if never written).
    #[inline]
    pub fn component_change_tick<T: 'static>(&self) -> u64 {
        self.components
            .get(&TypeId::of::<T>())
            .map_or(0, |store| store.last_changed())
    }

    pub fn spawn(&mut self) -> Entity {
        self.live_count += 1;
        self.spawn_count += 1;
        if let Some(index) = self.free_list.pop() {
            let idx = index as usize;
            self.alive[idx] = true;
            Entity {
                index,
                generation: self.generations[idx],
            }
        } else {
            let index = self.generations.len() as u32;
            self.generations.push(1);
            self.alive.push(true);
            Entity {
                index,
                generation: 1,
            }
        }
    }

    pub fn despawn(&mut self, entity: Entity) -> bool {
        if !self.is_alive(entity) {
            return false;
        }
        let idx = entity.index as usize;
        self.alive[idx] = false;
        self.generations[idx] = self.generations[idx].wrapping_add(1).max(1);
        self.free_list.push(entity.index);
        self.live_count = self.live_count.saturating_sub(1);
        self.despawn_count += 1;
        let tick = self.next_tick();

        for store in self.components.values_mut() {
            store.remove_entity(entity, tick);
        }
        true
    }

    #[inline]
    pub fn is_alive(&self, entity: Entity) -> bool {
        let idx = entity.index as usize;
        idx < self.alive.len() && self.alive[idx] && self.generations[idx] == entity.generation
    }

    #[inline]
    pub fn entity_count(&self) -> usize {
        self.live_count
    }

    pub fn entities(&self) -> Vec<Entity> {
        let mut out = Vec::with_capacity(self.live_count);
        for (idx, &is_live) in self.alive.iter().enumerate() {
            if is_live {
                out.push(Entity {
                    index: idx as u32,
                    generation: self.generations[idx],
                });
            }
        }
        out
    }

    /// Zero-allocation iterator over all live entities.
    #[inline]
    pub fn iter_entities(&self) -> impl Iterator<Item = Entity> + '_ {
        self.alive
            .iter()
            .enumerate()
            .filter(|&(_, &is_live)| is_live)
            .map(|(idx, _)| Entity {
                index: idx as u32,
                generation: self.generations[idx],
            })
    }

    #[inline]
    pub fn insert_component<T: 'static>(&mut self, entity: Entity, component: T) -> bool {
        if !self.is_alive(entity) {
            return false;
        }
        let tick = self.next_tick();
        let entry = self
            .components
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(SparseSet::<T>::default()));
        let store = entry
            .as_any_mut()
            .downcast_mut::<SparseSet<T>>()
            .expect("component type mismatch");
        store.insert(entity, component, tick);
        true
    }

    #[inline]
    pub fn get_component<T: 'static>(&self, entity: Entity) -> Option<&T> {
        if !self.is_alive(entity) {
            return None;
        }
        self.components
            .get(&TypeId::of::<T>())
            .and_then(|b| b.as_any().downcast_ref::<SparseSet<T>>())
            .and_then(|store| store.get(entity))
    }

    #[inline]
    pub fn get_component_mut<T: 'static>(&mut self, entity: Entity) -> Option<&mut T> {
        if !self.is_alive(entity) {
            return None;
        }
        let tick = self.next_tick();
        self.components
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.as_any_mut().downcast_mut::<SparseSet<T>>())
            .and_then(|store| store.get_mut(entity, tick))
    }

    #[inline]
    pub fn remove_component<T: 'static>(&mut self, entity: Entity) -> Option<T> {
        let tick = self.next_tick();
        self.components
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.as_any_mut().downcast_mut::<SparseSet<T>>())
            .and_then(|store| store.remove(entity, tick))
    }

    /// Number of entities currently holding component `T`.
    #[inline]
    pub fn component_len<T: 'static>(&self) -> usize {
        self.components
            .get(&TypeId::of::<T>())
            .and_then(|b| b.as_any().downcast_ref::<SparseSet<T>>())
            .map_or(0, |store| store.dense_data.len())
    }

    /// Zero-allocation contiguous slice view of all `(Entity, &T)` pairs.
    #[inline]
    pub fn component_slices<T: 'static>(&self) -> (&[Entity], &[T]) {
        self.components
            .get(&TypeId::of::<T>())
            .and_then(|b| b.as_any().downcast_ref::<SparseSet<T>>())
            .map_or((&[], &[]), |store| {
                (&store.dense_entities, &store.dense_data)
            })
    }

    /// Zero-allocation iterator over all `(Entity, &T)` pairs.
    #[inline]
    pub fn iter_component<T: 'static>(&self) -> impl Iterator<Item = (Entity, &T)> {
        let (entities, data) = self.component_slices::<T>();
        entities.iter().copied().zip(data.iter())
    }

    /// Zero-allocation mutable iterator over all `(Entity, &mut T)` pairs.
    #[inline]
    pub fn iter_component_mut<T: 'static>(&mut self) -> impl Iterator<Item = (Entity, &mut T)> {
        let tick = self.next_tick();
        let slices = self
            .components
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.as_any_mut().downcast_mut::<SparseSet<T>>())
            .map(|store| {
                if !store.dense_data.is_empty() {
                    store.last_changed = tick;
                }
                (&store.dense_entities[..], &mut store.dense_data[..])
            });
        let (entities, data) = slices.unwrap_or((&[], &mut []));
        entities.iter().copied().zip(data.iter_mut())
    }

    pub fn query<T: 'static>(&self) -> Vec<(Entity, &T)> {
        let (entities, data) = self.component_slices::<T>();
        let mut out = Vec::with_capacity(entities.len());
        for (&e, c) in entities.iter().zip(data.iter()) {
            out.push((e, c));
        }
        out
    }

    #[inline]
    pub fn insert_resource<R: 'static>(&mut self, resource: R) {
        self.resources.insert(TypeId::of::<R>(), Box::new(resource));
    }

    #[inline]
    pub fn get_resource<R: 'static>(&self) -> Option<&R> {
        self.resources
            .get(&TypeId::of::<R>())
            .and_then(|r| r.downcast_ref::<R>())
    }

    #[inline]
    pub fn get_resource_mut<R: 'static>(&mut self) -> Option<&mut R> {
        self.resources
            .get_mut(&TypeId::of::<R>())
            .and_then(|r| r.downcast_mut::<R>())
    }

    #[inline]
    pub fn remove_resource<R: 'static>(&mut self) -> Option<R> {
        self.resources
            .remove(&TypeId::of::<R>())
            .and_then(|r| r.downcast::<R>().ok())
            .map(|b| *b)
    }

    #[inline]
    pub fn resource_or_default<R: Default + 'static>(&mut self) -> &mut R {
        self.resources
            .entry(TypeId::of::<R>())
            .or_insert_with(|| Box::new(R::default()))
            .downcast_mut::<R>()
            .expect("resource type mismatch")
    }

    pub fn send_event<E: 'static>(&mut self, event: E) {
        let entry = self
            .events
            .entry(TypeId::of::<E>())
            .or_insert_with(|| Box::new(EventQueue::<E>::default()));
        let queue = entry
            .as_any_mut()
            .downcast_mut::<EventQueue<E>>()
            .expect("event type mismatch");
        queue.items.push(event);
    }

    pub fn read_events<E: 'static>(&self) -> &[E] {
        self.events
            .get(&TypeId::of::<E>())
            .and_then(|b| b.as_any().downcast_ref::<EventQueue<E>>())
            .map(|q| q.items.as_slice())
            .unwrap_or(&[])
    }

    pub fn drain_events<E: 'static>(&mut self) -> Vec<E> {
        self.events
            .get_mut(&TypeId::of::<E>())
            .and_then(|b| b.as_any_mut().downcast_mut::<EventQueue<E>>())
            .map(|q| std::mem::take(&mut q.items))
            .unwrap_or_default()
    }

    pub fn clear_events(&mut self) {
        for queue in self.events.values_mut() {
            queue.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_set_swap_remove_preserves_remaining_components_and_ticks() {
        let mut world = World::new();
        let a = world.spawn();
        let b = world.spawn();
        let c = world.spawn();
        assert_eq!(world.spawn_count(), 3);
        assert_eq!(world.despawn_count(), 0);

        let t0 = world.component_change_tick::<u32>();
        world.insert_component(a, 10u32);
        world.insert_component(b, 20u32);
        world.insert_component(c, 30u32);
        let t1 = world.component_change_tick::<u32>();
        assert!(t1 > t0);
        assert_eq!(world.component_len::<u32>(), 3);

        // Despawn the first entity to exercise swap-remove in the dense array.
        assert!(world.despawn(a));
        assert_eq!(world.despawn_count(), 1);
        assert_eq!(world.get_component::<u32>(a), None);
        assert_eq!(world.get_component::<u32>(b), Some(&20));
        assert_eq!(world.get_component::<u32>(c), Some(&30));
        assert_eq!(world.component_len::<u32>(), 2);

        // Reuse the freed slot; stale entity `a` must still miss while `d` works.
        let d = world.spawn();
        assert_eq!(d.index, a.index);
        assert_ne!(d.generation, a.generation);
        assert_eq!(world.get_component::<u32>(d), None);
        world.insert_component(d, 40u32);
        assert_eq!(world.get_component::<u32>(a), None);
        assert_eq!(world.get_component::<u32>(d), Some(&40));

        // Zero-alloc iterators and slices must visit all live components.
        let mut sum = 0u32;
        for (_, v) in world.iter_component::<u32>() {
            sum += *v;
        }
        assert_eq!(sum, 90);
        for (_, v) in world.iter_component_mut::<u32>() {
            *v += 1;
        }
        assert_eq!(world.get_component::<u32>(b), Some(&21));
        assert_eq!(world.get_component::<u32>(c), Some(&31));
        assert_eq!(world.get_component::<u32>(d), Some(&41));
    }
}
