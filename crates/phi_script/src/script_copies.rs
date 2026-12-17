//! The shared data that the scripts last had, so Rust can send the changes of other tools.
//!
//! Rust has no change ticks, and many writers (RPC, animation, prefab placement) change the world
//! without the command bus. So this compares the world with a copy, as bevy_rapier compares with
//! the last value that it synced (ADR 0018).

use std::collections::HashMap;

use phi_core::{Entity, EntityHashMap, Quat, Transform2D, Transform3D, Vec3, World};
use phi_scene::{
    Mesh3D, PointLight, SceneError, SpotLight, Sprite2D, TextureCamera2D, TextureCamera3D,
    ViewLayer,
};
use serde::Serialize;

use crate::wire_body_pose::WireBodyPose3D;
use crate::wire_render_data::WireRenderData;
use crate::wire_transforms::{WireTransform2D, WireTransform3D, WireTransforms};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum WireDataKey {
    Transform2d,
    Transform3d,
    Sprite2d,
    Mesh3d,
    TextureCamera2d,
    TextureCamera3d,
    ViewLayer,
    PointLight,
    SpotLight,
}

/// The current value of each component that changed after the scripts last had it. A changed
/// key with no value means that the entity lost the component.
#[derive(Debug, Serialize)]
pub(crate) struct WireEntityUpdate {
    id: i64,
    changed: Vec<WireDataKey>,
    #[serde(flatten)]
    transforms: WireTransforms,
    /// Present when a render component changed.
    #[serde(flatten)]
    render: Option<WireRenderData>,
}

#[derive(Clone, Copy, Default, PartialEq)]
struct SharedData {
    transform2d: Option<Transform2D>,
    transform3d: Option<Transform3D>,
    sprite2d: Option<Sprite2D>,
    mesh3d: Option<Mesh3D>,
    texture_camera2d: Option<TextureCamera2D>,
    texture_camera3d: Option<TextureCamera3D>,
    view_layer: Option<ViewLayer>,
    point_light: Option<PointLight>,
    spot_light: Option<SpotLight>,
}

/// The component tables that the copies compare. A pass finds each table one time, and skips a
/// component that no entity has, so entities with only a transform cost two lookups.
struct SharedTables<'w> {
    transform2d: Option<&'w EntityHashMap<Transform2D>>,
    transform3d: Option<&'w EntityHashMap<Transform3D>>,
    sprite2d: Option<&'w EntityHashMap<Sprite2D>>,
    mesh3d: Option<&'w EntityHashMap<Mesh3D>>,
    texture_camera2d: Option<&'w EntityHashMap<TextureCamera2D>>,
    texture_camera3d: Option<&'w EntityHashMap<TextureCamera3D>>,
    view_layer: Option<&'w EntityHashMap<ViewLayer>>,
    point_light: Option<&'w EntityHashMap<PointLight>>,
    spot_light: Option<&'w EntityHashMap<SpotLight>>,
}

fn table<T: 'static>(world: &World) -> Option<&EntityHashMap<T>> {
    world.components::<T>().filter(|table| !table.is_empty())
}

fn copied<T: Copy>(table: Option<&EntityHashMap<T>>, entity: Entity) -> Option<T> {
    table.and_then(|table| table.get(&entity)).copied()
}

impl<'w> SharedTables<'w> {
    fn new(world: &'w World) -> Self {
        Self {
            transform2d: table(world),
            transform3d: table(world),
            sprite2d: table(world),
            mesh3d: table(world),
            texture_camera2d: table(world),
            texture_camera3d: table(world),
            view_layer: table(world),
            point_light: table(world),
            spot_light: table(world),
        }
    }

    fn read(&self, entity: Entity) -> SharedData {
        SharedData {
            transform2d: copied(self.transform2d, entity),
            transform3d: copied(self.transform3d, entity),
            sprite2d: copied(self.sprite2d, entity),
            mesh3d: copied(self.mesh3d, entity),
            texture_camera2d: copied(self.texture_camera2d, entity),
            texture_camera3d: copied(self.texture_camera3d, entity),
            view_layer: copied(self.view_layer, entity),
            point_light: copied(self.point_light, entity),
            spot_light: copied(self.spot_light, entity),
        }
    }
}

impl SharedData {
    fn render_changes(&self, copy: &Self) -> [(bool, WireDataKey); 7] {
        [
            (self.sprite2d != copy.sprite2d, WireDataKey::Sprite2d),
            (self.mesh3d != copy.mesh3d, WireDataKey::Mesh3d),
            (
                self.texture_camera2d != copy.texture_camera2d,
                WireDataKey::TextureCamera2d,
            ),
            (
                self.texture_camera3d != copy.texture_camera3d,
                WireDataKey::TextureCamera3d,
            ),
            (self.view_layer != copy.view_layer, WireDataKey::ViewLayer),
            (
                self.point_light != copy.point_light,
                WireDataKey::PointLight,
            ),
            (self.spot_light != copy.spot_light, WireDataKey::SpotLight),
        ]
    }

    /// The scripts get each body pose in `body_poses`, so a pose is not a change.
    fn with_pose(mut self, pose: Option<&WireBodyPose3D>) -> Self {
        if let (Some(transform), Some(pose)) = (&mut self.transform3d, pose) {
            transform.position = Vec3::from_array(pose.position);
            transform.rotation = Quat::from_array(pose.rotation);
        }
        self
    }
}

#[derive(Default)]
pub(crate) struct ScriptCopies {
    copies: HashMap<i64, SharedData>,
}

impl ScriptCopies {
    /// Compares the world with the copies. The scripts get these updates until a step succeeds,
    /// because `refresh` replaces the copies only after a successful step.
    pub(crate) fn updates(
        &self,
        world: &World,
        js_to_world: &HashMap<i64, Entity>,
        body_poses: &[WireBodyPose3D],
    ) -> Result<Vec<WireEntityUpdate>, SceneError> {
        let poses: HashMap<i64, &WireBodyPose3D> =
            body_poses.iter().map(|pose| (pose.id, pose)).collect();
        let tables = SharedTables::new(world);
        let mut updates = Vec::new();
        for (&id, copy) in &self.copies {
            let Some(&entity) = js_to_world.get(&id) else {
                continue;
            };
            if !world.is_alive(entity) {
                continue;
            }
            let current = tables.read(entity);
            let copy = copy.with_pose(poses.get(&id).copied());
            let mut changed = Vec::new();
            if current.transform2d != copy.transform2d {
                changed.push(WireDataKey::Transform2d);
            }
            if current.transform3d != copy.transform3d {
                changed.push(WireDataKey::Transform3d);
            }
            let transform_count = changed.len();
            changed.extend(
                current
                    .render_changes(&copy)
                    .into_iter()
                    .filter_map(|(differs, key)| differs.then_some(key)),
            );
            if changed.is_empty() {
                continue;
            }
            let render = (changed.len() > transform_count)
                .then(|| WireRenderData::from_world(world, entity))
                .transpose()?;
            updates.push(WireEntityUpdate {
                id,
                changed,
                transforms: WireTransforms {
                    transform2d: current.transform2d.as_ref().map(WireTransform2D::from),
                    transform3d: current.transform3d.as_ref().map(WireTransform3D::from),
                },
                render,
            });
        }
        updates.sort_unstable_by_key(|update| update.id);
        Ok(updates)
    }

    /// After a successful step and its commands, the scripts have the values of the world, apart
    /// from the values that Rust refused.
    pub(crate) fn refresh(&mut self, world: &World, world_to_js: &EntityHashMap<i64>) {
        let tables = SharedTables::new(world);
        self.copies.clear();
        self.copies.extend(
            world_to_js
                .iter()
                .filter(|(&entity, _)| world.is_alive(entity))
                .map(|(&entity, &id)| (id, tables.read(entity))),
        );
    }

    pub(crate) fn clear(&mut self) {
        self.copies.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phi_core::Vec2;

    fn world_with_entity() -> (World, Entity, EntityHashMap<i64>, HashMap<i64, Entity>) {
        let mut world = World::default();
        let entity = world.spawn();
        world.insert_component(entity, Transform2D::default());
        world.insert_component(entity, Transform3D::default());
        let mut world_to_js = EntityHashMap::default();
        world_to_js.insert(entity, 1);
        let js_to_world = HashMap::from([(1, entity)]);
        (world, entity, world_to_js, js_to_world)
    }

    #[test]
    fn an_unchanged_world_gives_no_update() {
        let (world, _, world_to_js, js_to_world) = world_with_entity();
        let mut copies = ScriptCopies::default();
        copies.refresh(&world, &world_to_js);

        assert!(copies
            .updates(&world, &js_to_world, &[])
            .unwrap()
            .is_empty());
    }

    #[test]
    fn an_update_lists_only_the_changed_component() {
        let (mut world, entity, world_to_js, js_to_world) = world_with_entity();
        let mut copies = ScriptCopies::default();
        copies.refresh(&world, &world_to_js);
        world
            .get_component_mut::<Transform2D>(entity)
            .unwrap()
            .position = Vec2::new(3.0, 0.0);

        let updates = copies.updates(&world, &js_to_world, &[]).unwrap();

        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].changed, [WireDataKey::Transform2d]);
    }

    #[test]
    fn a_removed_component_is_a_change_with_no_value() {
        let (mut world, entity, world_to_js, js_to_world) = world_with_entity();
        let mut copies = ScriptCopies::default();
        copies.refresh(&world, &world_to_js);
        world.remove_component::<Transform3D>(entity);

        let updates = copies.updates(&world, &js_to_world, &[]).unwrap();

        assert_eq!(updates[0].changed, [WireDataKey::Transform3d]);
        assert!(updates[0].transforms.transform3d.is_none());
    }

    #[test]
    fn a_render_change_sends_the_render_data() {
        let (mut world, entity, world_to_js, js_to_world) = world_with_entity();
        world.insert_component(entity, Sprite2D::default());
        let mut copies = ScriptCopies::default();
        copies.refresh(&world, &world_to_js);
        world
            .get_component_mut::<Sprite2D>(entity)
            .unwrap()
            .emissive = 2.0;

        let updates = copies.updates(&world, &js_to_world, &[]).unwrap();

        assert_eq!(updates[0].changed, [WireDataKey::Sprite2d]);
        assert!(updates[0].render.as_ref().unwrap().sprite2d.is_some());
    }

    #[test]
    fn a_body_pose_is_not_a_change() {
        let (mut world, entity, world_to_js, js_to_world) = world_with_entity();
        let mut copies = ScriptCopies::default();
        copies.refresh(&world, &world_to_js);
        let moved = Vec3::new(1.0, 2.0, 3.0);
        world
            .get_component_mut::<Transform3D>(entity)
            .unwrap()
            .position = moved;
        let pose = WireBodyPose3D {
            id: 1,
            position: moved.to_array(),
            rotation: Quat::IDENTITY.to_array(),
            linear_velocity: [0.0; 3],
            angular_velocity: [0.0; 3],
        };

        assert!(copies
            .updates(&world, &js_to_world, &[pose])
            .unwrap()
            .is_empty());
    }
}
