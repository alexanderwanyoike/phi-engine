use std::any::{Any, TypeId};

use crate::entity::Entity;
use crate::hash::{EntityHashMap, TypeIdMap};
use crate::math::Time;

trait AnyComponentMap {
    fn remove_entity(&mut self, entity: Entity);
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

struct ComponentMap<T: 'static> {
    data: EntityHashMap<T>,
}

impl<T: 'static> Default for ComponentMap<T> {
    fn default() -> Self {
        Self {
            data: EntityHashMap::default(),
        }
    }
}

impl<T: 'static> AnyComponentMap for ComponentMap<T> {
    fn remove_entity(&mut self, entity: Entity) {
        self.data.remove(&entity);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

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
    components: TypeIdMap<Box<dyn AnyComponentMap>>,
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
            components: TypeIdMap::default(),
            resources: TypeIdMap::default(),
            events: TypeIdMap::default(),
        };
        world.insert_resource(Time::default());
        world
    }

    pub fn spawn(&mut self) -> Entity {
        self.live_count += 1;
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

        for map in self.components.values_mut() {
            map.remove_entity(entity);
        }
        true
    }

    pub fn is_alive(&self, entity: Entity) -> bool {
        let idx = entity.index as usize;
        idx < self.alive.len() && self.alive[idx] && self.generations[idx] == entity.generation
    }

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

    pub fn insert_component<T: 'static>(&mut self, entity: Entity, component: T) -> bool {
        if !self.is_alive(entity) {
            return false;
        }
        let entry = self
            .components
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Box::new(ComponentMap::<T>::default()));
        let map = entry
            .as_any_mut()
            .downcast_mut::<ComponentMap<T>>()
            .expect("component type mismatch");
        map.data.insert(entity, component);
        true
    }

    pub fn get_component<T: 'static>(&self, entity: Entity) -> Option<&T> {
        if !self.is_alive(entity) {
            return None;
        }
        self.components
            .get(&TypeId::of::<T>())
            .and_then(|b| b.as_any().downcast_ref::<ComponentMap<T>>())
            .and_then(|map| map.data.get(&entity))
    }

    pub fn get_component_mut<T: 'static>(&mut self, entity: Entity) -> Option<&mut T> {
        if !self.is_alive(entity) {
            return None;
        }
        self.components
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.as_any_mut().downcast_mut::<ComponentMap<T>>())
            .and_then(|map| map.data.get_mut(&entity))
    }

    pub fn remove_component<T: 'static>(&mut self, entity: Entity) -> Option<T> {
        self.components
            .get_mut(&TypeId::of::<T>())
            .and_then(|b| b.as_any_mut().downcast_mut::<ComponentMap<T>>())
            .and_then(|map| map.data.remove(&entity))
    }

    /// The table of one component, so a reader of many entities finds the table once.
    pub fn components<T: 'static>(&self) -> Option<&EntityHashMap<T>> {
        self.components
            .get(&TypeId::of::<T>())
            .and_then(|b| b.as_any().downcast_ref::<ComponentMap<T>>())
            .map(|map| &map.data)
    }

    pub fn query<T: 'static>(&self) -> Vec<(Entity, &T)> {
        let Some(map) = self
            .components
            .get(&TypeId::of::<T>())
            .and_then(|b| b.as_any().downcast_ref::<ComponentMap<T>>())
        else {
            return Vec::new();
        };
        map.data.iter().map(|(&e, c)| (e, c)).collect()
    }

    pub fn insert_resource<R: 'static>(&mut self, resource: R) {
        self.resources.insert(TypeId::of::<R>(), Box::new(resource));
    }

    pub fn get_resource<R: 'static>(&self) -> Option<&R> {
        self.resources
            .get(&TypeId::of::<R>())
            .and_then(|r| r.downcast_ref::<R>())
    }

    pub fn get_resource_mut<R: 'static>(&mut self) -> Option<&mut R> {
        self.resources
            .get_mut(&TypeId::of::<R>())
            .and_then(|r| r.downcast_mut::<R>())
    }

    pub fn remove_resource<R: 'static>(&mut self) -> Option<R> {
        self.resources
            .remove(&TypeId::of::<R>())
            .and_then(|r| r.downcast::<R>().ok())
            .map(|b| *b)
    }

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
