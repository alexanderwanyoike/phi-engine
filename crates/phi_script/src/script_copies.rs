//! The shared data that the scripts last had, so Rust can send the changes of other tools.
//!
//! Rust has no change ticks, and many writers (RPC, animation, prefab placement) change the world
//! without the command bus. So this compares the world with a copy, as bevy_rapier compares with
//! the last value that it synced (ADR 0018).

use std::collections::{HashMap, HashSet};

use phi_core::{Entity, EntityHashMap, Quat, Transform2D, Transform3D, Vec2, Vec3, World};
use phi_scene::{
    has_owned_pose_history_3d, physics_dimension, Body, CharacterBody, Collider2D, Collider3D,
    Hidden, Joint, Mesh3D, PhysicsDimension, PointLight, SceneError, SpotLight, Sprite2D,
    TextureCamera2D, TextureCamera3D, ViewLayer,
};
use serde::Serialize;

use crate::bridge::StepPayload;
use crate::local_reads::LocalReads;
use crate::wire_body_pose::{WireBodyPose2D, WireBodyPose3D, WireBodyPoses};
use crate::wire_physics_data::WirePhysicsData;
use crate::wire_render_data::WireRenderData;
use crate::wire_transforms::{WireTransform2D, WireTransform3D, WireTransforms};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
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
    Body,
    Collider2d,
    Collider3d,
    CharacterBody,
    Joint,
    Hidden,
}

/// The current value of each component that changed after the scripts last had it. A changed
/// key with no value means that the entity lost the component.
#[derive(Debug, Serialize)]
pub(crate) struct WireEntityUpdate<'w> {
    id: i64,
    changed: Vec<WireDataKey>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    hidden: bool,
    #[serde(flatten)]
    transforms: WireTransforms,
    /// Present when a render component changed.
    #[serde(flatten)]
    render: Option<WireRenderData>,
    /// Present when a physics component changed.
    #[serde(flatten)]
    physics: Option<WirePhysicsData<'w>>,
}

#[derive(Clone, Default, PartialEq)]
struct SharedData {
    hidden: bool,
    transform2d: Option<Transform2D>,
    transform3d: Option<Transform3D>,
    sprite2d: Option<Sprite2D>,
    mesh3d: Option<Mesh3D>,
    texture_camera2d: Option<TextureCamera2D>,
    texture_camera3d: Option<TextureCamera3D>,
    view_layer: Option<ViewLayer>,
    point_light: Option<PointLight>,
    spot_light: Option<SpotLight>,
    body: Option<Body>,
    collider2d: Option<Collider2D>,
    collider3d: Option<Collider3D>,
    character_body: Option<CharacterBody>,
    joint: Option<SharedJoint>,
}

/// The script class and the vectors of a joint depend on the dimension of its body.
#[derive(Clone, Copy, PartialEq)]
struct SharedJoint {
    joint: Joint,
    dimension: Option<PhysicsDimension>,
}

/// The component tables that the copies compare. A pass finds each table one time, and not one
/// time for each entity.
struct SharedTables<'w> {
    world: &'w World,
    hidden: Option<&'w EntityHashMap<Hidden>>,
    transform2d: Option<&'w EntityHashMap<Transform2D>>,
    transform3d: Option<&'w EntityHashMap<Transform3D>>,
    sprite2d: Option<&'w EntityHashMap<Sprite2D>>,
    mesh3d: Option<&'w EntityHashMap<Mesh3D>>,
    texture_camera2d: Option<&'w EntityHashMap<TextureCamera2D>>,
    texture_camera3d: Option<&'w EntityHashMap<TextureCamera3D>>,
    view_layer: Option<&'w EntityHashMap<ViewLayer>>,
    point_light: Option<&'w EntityHashMap<PointLight>>,
    spot_light: Option<&'w EntityHashMap<SpotLight>>,
    body: Option<&'w EntityHashMap<Body>>,
    collider2d: Option<&'w EntityHashMap<Collider2D>>,
    collider3d: Option<&'w EntityHashMap<Collider3D>>,
    character_body: Option<&'w EntityHashMap<CharacterBody>>,
    joint: Option<&'w EntityHashMap<Joint>>,
}

fn copied<T: Clone>(table: Option<&EntityHashMap<T>>, entity: Entity) -> Option<T> {
    table.and_then(|table| table.get(&entity)).cloned()
}

impl<'w> SharedTables<'w> {
    fn new(world: &'w World) -> Self {
        Self {
            world,
            hidden: world.components(),
            transform2d: world.components(),
            transform3d: world.components(),
            sprite2d: world.components(),
            mesh3d: world.components(),
            texture_camera2d: world.components(),
            texture_camera3d: world.components(),
            view_layer: world.components(),
            point_light: world.components(),
            spot_light: world.components(),
            body: world.components(),
            collider2d: world.components(),
            collider3d: world.components(),
            character_body: world.components(),
            joint: world.components(),
        }
    }

    fn read(&self, entity: Entity) -> SharedData {
        SharedData {
            hidden: self.hidden.is_some_and(|table| table.contains_key(&entity)),
            transform2d: copied(self.transform2d, entity),
            transform3d: copied(self.transform3d, entity),
            sprite2d: copied(self.sprite2d, entity),
            mesh3d: copied(self.mesh3d, entity),
            texture_camera2d: copied(self.texture_camera2d, entity),
            texture_camera3d: copied(self.texture_camera3d, entity),
            view_layer: copied(self.view_layer, entity),
            point_light: copied(self.point_light, entity),
            spot_light: copied(self.spot_light, entity),
            body: copied(self.body, entity),
            collider2d: copied(self.collider2d, entity),
            collider3d: copied(self.collider3d, entity),
            character_body: copied(self.character_body, entity),
            joint: copied(self.joint, entity).map(|joint| SharedJoint {
                joint,
                dimension: physics_dimension(self.world, entity),
            }),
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

    /// The scripts apply the keys in this order. A collider can change the class of the body and of
    /// the character body, so the colliders come first.
    fn physics_changes(&self, copy: &Self) -> [(bool, WireDataKey); 5] {
        [
            (self.collider2d != copy.collider2d, WireDataKey::Collider2d),
            (self.collider3d != copy.collider3d, WireDataKey::Collider3d),
            (self.body != copy.body, WireDataKey::Body),
            (
                self.character_body != copy.character_body,
                WireDataKey::CharacterBody,
            ),
            (self.joint != copy.joint, WireDataKey::Joint),
        ]
    }

    /// The scripts get each body pose in the step data, so a pose is not a change.
    fn transform2d_with_pose(&self, pose: Option<&WireBodyPose2D>) -> Option<Transform2D> {
        let mut transform = self.transform2d?;
        if let Some(pose) = pose {
            transform.position = Vec2::from_array(pose.position);
            transform.rotation = pose.rotation;
        }
        Some(transform)
    }

    fn transform3d_with_pose(&self, pose: Option<&WireBodyPose3D>) -> Option<Transform3D> {
        let mut transform = self.transform3d?;
        if let Some(pose) = pose {
            transform.position = Vec3::from_array(pose.position);
            transform.rotation = Quat::from_array(pose.rotation);
        }
        Some(transform)
    }
}

/// What the scripts get of the changes of other tools in a phase.
#[derive(Default)]
pub(crate) struct CopyChanges<'w> {
    pub(crate) updates: Vec<WireEntityUpdate<'w>>,
    pub(crate) reads: LocalReads,
}

#[derive(Default)]
pub(crate) struct ScriptCopies {
    copies: HashMap<i64, SharedData>,
    /// The entities whose 3D transform the scripts read on demand in the last successful step and
    /// in the failed steps after it.
    on_demand: HashSet<i64>,
    /// The keys that the failed steps after the last successful step sent. The scripts can have
    /// those values, so an equal copy does not show that the scripts have the value of the world.
    unaccepted: HashMap<i64, HashSet<WireDataKey>>,
}

impl ScriptCopies {
    /// Compares the world with the copies. The scripts get these changes until a step succeeds,
    /// because `refresh` replaces the copies only after a successful step. They also get each key
    /// that a failed step sent, because the world can go back to the copy after that step.
    ///
    /// The 3D transform of a bone that a Rust system poses goes into `reads` and not into an
    /// update, with the rules of ADR 0018 for a bone that stops being posed or is removed.
    pub(crate) fn updates<'w>(
        &self,
        world: &'w World,
        js_to_world: &HashMap<i64, Entity>,
        body_poses: &WireBodyPoses,
    ) -> Result<CopyChanges<'w>, SceneError> {
        let poses_2d: HashMap<i64, &WireBodyPose2D> =
            body_poses.two.iter().map(|pose| (pose.id, pose)).collect();
        let poses_3d: HashMap<i64, &WireBodyPose3D> = body_poses
            .three
            .iter()
            .map(|pose| (pose.id, pose))
            .collect();
        let tables = SharedTables::new(world);
        let mut changes = CopyChanges::default();
        for (&id, copy) in &self.copies {
            let Some(entity) = js_to_world
                .get(&id)
                .copied()
                .filter(|&entity| world.is_alive(entity))
            else {
                if let Some(transform) = copy.transform3d.filter(|_| self.on_demand.contains(&id)) {
                    changes.reads.insert(id, transform);
                }
                continue;
            };
            let current = tables.read(entity);
            let unaccepted = self.unaccepted.get(&id);
            let is_unaccepted = |key| unaccepted.is_some_and(|keys| keys.contains(&key));
            let mut changed = Vec::new();
            if current.hidden != copy.hidden || is_unaccepted(WireDataKey::Hidden) {
                changed.push(WireDataKey::Hidden);
            }
            if current.transform2d != copy.transform2d_with_pose(poses_2d.get(&id).copied())
                || is_unaccepted(WireDataKey::Transform2d)
            {
                changed.push(WireDataKey::Transform2d);
            }
            match current.transform3d {
                Some(transform)
                    if copy.transform3d.is_some()
                        && !is_unaccepted(WireDataKey::Transform3d)
                        && has_owned_pose_history_3d(world, entity) =>
                {
                    changes.reads.insert(id, transform);
                }
                _ if self.on_demand.contains(&id)
                    || is_unaccepted(WireDataKey::Transform3d)
                    || current.transform3d
                        != copy.transform3d_with_pose(poses_3d.get(&id).copied()) =>
                {
                    changed.push(WireDataKey::Transform3d);
                }
                _ => {}
            }
            let direct_count = changed.len();
            changed.extend(
                current
                    .render_changes(copy)
                    .into_iter()
                    .filter_map(|(differs, key)| (differs || is_unaccepted(key)).then_some(key)),
            );
            let render_count = changed.len();
            changed.extend(
                current
                    .physics_changes(copy)
                    .into_iter()
                    .filter_map(|(differs, key)| (differs || is_unaccepted(key)).then_some(key)),
            );
            if changed.is_empty() {
                continue;
            }
            let render = (render_count > direct_count)
                .then(|| WireRenderData::from_world(world, entity))
                .transpose()?;
            let physics =
                (changed.len() > render_count).then(|| WirePhysicsData::from_world(world, entity));
            changes.updates.push(WireEntityUpdate {
                id,
                changed,
                hidden: current.hidden,
                transforms: WireTransforms {
                    transform2d: current.transform2d.as_ref().map(WireTransform2D::from),
                    transform3d: current.transform3d.as_ref().map(WireTransform3D::from),
                },
                render,
                physics,
            });
        }
        changes.updates.sort_unstable_by_key(|update| update.id);
        Ok(changes)
    }

    /// The reads of the end of a scene, which has no updates: the poses of the last step.
    pub(crate) fn last_reads(&self) -> LocalReads {
        let mut reads = LocalReads::default();
        for &id in &self.on_demand {
            if let Some(transform) = self.copies.get(&id).and_then(|copy| copy.transform3d) {
                reads.insert(id, transform);
            }
        }
        reads
    }

    /// After a failed step, the scripts can have all, some or none of its data. They keep the data
    /// of a new entity from the first step that gave it, so that data becomes its copy.
    pub(crate) fn retry(
        &mut self,
        world: &World,
        js_to_world: &HashMap<i64, Entity>,
        sent: &StepPayload<'_>,
    ) {
        let tables = SharedTables::new(world);
        for new in &sent.new_entities {
            if let Some(&entity) = js_to_world.get(&new.id) {
                self.copies
                    .entry(new.id)
                    .or_insert_with(|| tables.read(entity));
            }
        }
        self.on_demand.extend(&sent.local_reads);
        for update in &sent.entity_updates {
            self.unaccepted
                .entry(update.id)
                .or_default()
                .extend(&update.changed);
        }
        let poses_2d = sent.body_poses_2d.iter().map(|pose| pose.id);
        let poses_3d = sent.body_poses.iter().map(|pose| pose.id);
        for (id, key) in poses_2d
            .map(|id| (id, WireDataKey::Transform2d))
            .chain(poses_3d.map(|id| (id, WireDataKey::Transform3d)))
        {
            self.unaccepted.entry(id).or_default().insert(key);
        }
    }

    /// After a successful step and its commands, the scripts have the values of the world, apart
    /// from the values that Rust refused, and they read on demand the transforms of `reads`.
    pub(crate) fn refresh(
        &mut self,
        world: &World,
        world_to_js: &EntityHashMap<i64>,
        reads: &LocalReads,
    ) {
        let tables = SharedTables::new(world);
        self.on_demand = reads.ids().into_iter().collect();
        self.unaccepted.clear();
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
        self.on_demand.clear();
        self.unaccepted.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        copies.refresh(&world, &world_to_js, &LocalReads::default());

        assert!(copies
            .updates(&world, &js_to_world, &WireBodyPoses::default())
            .unwrap()
            .updates
            .is_empty());
    }

    #[test]
    fn an_update_lists_only_the_changed_component() {
        let (mut world, entity, world_to_js, js_to_world) = world_with_entity();
        let mut copies = ScriptCopies::default();
        copies.refresh(&world, &world_to_js, &LocalReads::default());
        world
            .get_component_mut::<Transform2D>(entity)
            .unwrap()
            .position = Vec2::new(3.0, 0.0);

        let updates = copies
            .updates(&world, &js_to_world, &WireBodyPoses::default())
            .unwrap()
            .updates;

        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].changed, [WireDataKey::Transform2d]);
    }

    #[test]
    fn a_removed_component_is_a_change_with_no_value() {
        let (mut world, entity, world_to_js, js_to_world) = world_with_entity();
        let mut copies = ScriptCopies::default();
        copies.refresh(&world, &world_to_js, &LocalReads::default());
        world.remove_component::<Transform3D>(entity);

        let updates = copies
            .updates(&world, &js_to_world, &WireBodyPoses::default())
            .unwrap()
            .updates;

        assert_eq!(updates[0].changed, [WireDataKey::Transform3d]);
        assert!(updates[0].transforms.transform3d.is_none());
    }

    #[test]
    fn a_render_change_sends_the_render_data() {
        let (mut world, entity, world_to_js, js_to_world) = world_with_entity();
        world.insert_component(entity, Sprite2D::default());
        let mut copies = ScriptCopies::default();
        copies.refresh(&world, &world_to_js, &LocalReads::default());
        world
            .get_component_mut::<Sprite2D>(entity)
            .unwrap()
            .emissive = 2.0;

        let updates = copies
            .updates(&world, &js_to_world, &WireBodyPoses::default())
            .unwrap()
            .updates;

        assert_eq!(updates[0].changed, [WireDataKey::Sprite2d]);
        assert!(updates[0].render.as_ref().unwrap().sprite2d.is_some());
    }

    #[test]
    fn a_body_pose_is_not_a_change() {
        let (mut world, entity, world_to_js, js_to_world) = world_with_entity();
        let mut copies = ScriptCopies::default();
        copies.refresh(&world, &world_to_js, &LocalReads::default());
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
        let poses = WireBodyPoses {
            three: vec![pose],
            ..WireBodyPoses::default()
        };

        assert!(copies
            .updates(&world, &js_to_world, &poses)
            .unwrap()
            .updates
            .is_empty());
    }

    #[test]
    fn a_2d_body_pose_is_not_a_change() {
        let (mut world, entity, world_to_js, js_to_world) = world_with_entity();
        let mut copies = ScriptCopies::default();
        copies.refresh(&world, &world_to_js, &LocalReads::default());
        let transform = world.get_component_mut::<Transform2D>(entity).unwrap();
        transform.position = Vec2::new(1.0, 2.0);
        transform.rotation = 0.5;
        let poses = WireBodyPoses {
            two: vec![WireBodyPose2D {
                id: 1,
                position: [1.0, 2.0],
                rotation: 0.5,
                linear_velocity: [0.0; 2],
                angular_velocity: 0.0,
            }],
            ..WireBodyPoses::default()
        };
        assert!(copies
            .updates(&world, &js_to_world, &poses)
            .unwrap()
            .updates
            .is_empty());

        let transform = world.get_component_mut::<Transform2D>(entity).unwrap();
        transform.scale.x = 3.0;
        let updates = copies
            .updates(&world, &js_to_world, &poses)
            .unwrap()
            .updates;
        assert_eq!(updates[0].changed, [WireDataKey::Transform2d]);
    }
}
