use std::collections::BTreeMap;

use phi_core::{Entity, Name, World};
use phi_scene::{world_transform_2d, world_transform_3d, ChildOf, PointLight};
use phi_ui::{ElementId, ElementProps, UiTree};
use serde::{Deserialize, Serialize};

use state_keys::StateKeys;

mod state_keys;

/// The values of a game that a replay compares between the desktop and a browser.
///
/// Only entities with a position or a light count. An entity with a unique name is in the state
/// by its name. Entities that share a name, for example the parts of a prefab that a scene places
/// more than once, are in the state by their path. A path is the names of the named ancestors
/// from the top and then the name of the entity, joined with `/`, such as `LampStand1/LampBase`.
/// Entities that still share a key are only counted in `duplicates`. The key of an entity
/// changes to its path when a second entity with its name appears during the game, so give
/// unique names to the entities that a test reads.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    /// The world position of each named entity. A 2D-only position has Z zero.
    pub positions: BTreeMap<String, [f32; 3]>,
    /// The world position of each named 2D entity.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub positions2d: BTreeMap<String, [f32; 2]>,
    /// The affine world transform of each named 3D child, by matrix column.
    #[serde(
        rename = "worldTransforms3d",
        default,
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub world_transforms3d: BTreeMap<String, [f32; 12]>,
    /// The intensity of each named point light.
    pub lights: BTreeMap<String, f32>,
    /// The texts of the visible interface layers, in the order of the interface tree.
    pub texts: Vec<String>,
    /// The values of the bars of the visible interface layers, in the order of the tree.
    pub bars: Vec<f32>,
    /// The number of entities that share each key. Their values are not in the state.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub duplicates: BTreeMap<String, usize>,
}

impl GameState {
    pub fn of(world: &World) -> Self {
        let named: Vec<_> = world
            .query::<Name>()
            .into_iter()
            .filter(|(entity, _)| gives_value(world, *entity))
            .map(|(entity, Name(name))| (entity, name.as_str()))
            .collect();
        let keys = StateKeys::of(world, &named);
        let mut state = Self {
            duplicates: keys.duplicates,
            ..Self::default()
        };
        for (entity, key) in keys.entities {
            if let Some(transform) = world_transform_3d(world, entity) {
                state
                    .positions
                    .insert(key.clone(), transform.0.translation.to_array());
                if world.get_component::<ChildOf>(entity).is_some() {
                    state
                        .world_transforms3d
                        .insert(key.clone(), transform.0.to_cols_array());
                }
            }
            if let Some(transform) = world_transform_2d(world, entity) {
                let [x, y] = transform.affine.translation.to_array();
                state.positions.entry(key.clone()).or_insert([x, y, 0.0]);
                state
                    .positions2d
                    .insert(key.clone(), transform.affine.translation.to_array());
            }
            if let Some(light) = world.get_component::<PointLight>(entity) {
                state.lights.insert(key.clone(), light.intensity);
            }
        }
        if let Some(tree) = world.get_resource::<UiTree>() {
            tree.layers()
                .filter(|(_, layer)| layer.visible)
                .for_each(|(id, _)| state.add_interface(tree, id));
        }
        state
    }

    fn add_interface(&mut self, tree: &UiTree, id: ElementId) {
        match tree.get(id).map(|element| &element.props) {
            Some(ElementProps::Text(text)) => self.texts.push(text.content.clone()),
            Some(ElementProps::Bar(bar)) => self.bars.push(bar.value),
            _ => {}
        }
        for &child in tree.children(id) {
            self.add_interface(tree, child);
        }
    }
}

fn gives_value(world: &World, entity: Entity) -> bool {
    world_transform_3d(world, entity).is_some()
        || world_transform_2d(world, entity).is_some()
        || world.get_component::<PointLight>(entity).is_some()
}

#[cfg(test)]
mod tests {
    use phi_core::{Color, Name, Transform2D, Transform3D, World};
    use phi_scene::PointLight;
    use phi_ui::{
        BarProps, Element, ElementId, ElementProps, LayerProps, OwnerId, SizeToken, TextProps,
        TextSize, UiColor, UiTree,
    };
    use serde_json::json;

    use super::GameState;

    fn element(parent: Option<u32>, props: ElementProps) -> Element {
        Element {
            parent: parent.map(ElementId),
            owner: OwnerId(1),
            props,
        }
    }

    fn text(content: &str) -> ElementProps {
        ElementProps::Text(TextProps {
            font: None,
            content: content.to_owned(),
            size: TextSize::Token(SizeToken::Body),
            color: UiColor::hex(0xFFFFFF),
            outline: None,
            emissive: TextProps::DEFAULT_EMISSIVE,
        })
    }

    fn interface() -> UiTree {
        let mut tree = UiTree::new();
        let elements = [
            element(None, ElementProps::Layer(LayerProps::default())),
            element(Some(1), text("Night 1 of 3")),
            element(
                Some(1),
                ElementProps::Bar(BarProps {
                    value: 0.25,
                    width: 100.0,
                    height: 10.0,
                    fill: UiColor::hex(0xD98A4E),
                    track: UiColor::hex(0x15191B),
                }),
            ),
            element(
                None,
                ElementProps::Layer(LayerProps {
                    visible: false,
                    ..LayerProps::default()
                }),
            ),
            element(Some(4), text("Dawn")),
        ];
        for (index, element) in elements.into_iter().enumerate() {
            tree.insert(ElementId(index as u32 + 1), element).unwrap();
        }
        tree
    }

    fn world() -> World {
        let mut world = World::new();
        let warden = world.spawn();
        world.insert_component(warden, Name("Warden".to_owned()));
        world.insert_component(warden, Transform3D::from_xyz(1.0, 0.7, -2.5));
        let lamp = world.spawn();
        world.insert_component(lamp, Name("Lamp1".to_owned()));
        world.insert_component(lamp, Transform3D::from_xyz(4.0, 0.0, 3.0));
        world.insert_component(lamp, PointLight::new(Color::WHITE, 6.5, 4.0));
        let unnamed = world.spawn();
        world.insert_component(unnamed, Transform3D::from_xyz(9.0, 9.0, 9.0));
        world.insert_resource(interface());
        world
    }

    #[test]
    fn the_state_has_the_named_positions_and_lights_and_the_visible_interface() {
        let state = GameState::of(&world());

        assert_eq!(
            serde_json::to_value(state).unwrap(),
            json!({
                "positions": { "Lamp1": [4.0, 0.0, 3.0], "Warden": [1.0, 0.7_f32, -2.5] },
                "lights": { "Lamp1": 6.5 },
                "texts": ["Night 1 of 3"],
                "bars": [0.25],
            })
        );
    }

    #[test]
    fn the_state_has_named_2d_positions_in_the_xy_plane() {
        let mut world = World::new();
        let player = world.spawn();
        world.insert_component(player, Name("Player".to_owned()));
        world.insert_component(player, Transform2D::from_xy(3.0, 5.0).with_z(2.0));
        let unnamed = world.spawn();
        world.insert_component(unnamed, Transform2D::from_xy(7.0, 9.0));

        assert_eq!(
            GameState::of(&world).positions,
            [("Player".to_owned(), [3.0, 5.0, 0.0])].into(),
        );
    }

    #[test]
    fn a_named_child_has_its_world_position_in_the_state() {
        let mut world = World::new();
        let parent = world.spawn();
        world.insert_component(parent, Transform3D::from_xyz(4.0, 5.0, 6.0));
        let child = world.spawn();
        world.insert_component(child, Name("child".into()));
        world.insert_component(child, Transform3D::from_xyz(1.0, 2.0, 3.0));
        phi_scene::set_parent(
            &mut world,
            child,
            Some(parent),
            phi_scene::KeepTransform::Local,
        )
        .unwrap();
        assert_eq!(GameState::of(&world).positions["child"], [5.0, 7.0, 9.0]);
    }

    fn named(
        world: &mut World,
        name: &str,
        x: f32,
        parent: Option<phi_core::Entity>,
    ) -> phi_core::Entity {
        let entity = world.spawn();
        world.insert_component(entity, Name(name.to_owned()));
        world.insert_component(entity, Transform3D::from_xyz(x, 0.0, 0.0));
        if parent.is_some() {
            phi_scene::set_parent(world, entity, parent, phi_scene::KeepTransform::Local).unwrap();
        }
        entity
    }

    #[test]
    fn entities_with_the_same_path_are_counted_and_not_in_the_values() {
        let mut world = World::new();
        named(&mut world, "Twin", 1.0, None);
        named(&mut world, "Twin", 2.0, None);
        named(&mut world, "Single", 3.0, None);

        let state = serde_json::to_value(GameState::of(&world)).unwrap();

        assert_eq!(state["positions"], json!({ "Single": [3.0, 0.0, 0.0] }));
        assert_eq!(state["duplicates"], json!({ "Twin": 2 }));
    }

    #[test]
    fn a_unique_name_that_is_the_path_of_another_entity_is_a_duplicate() {
        let mut world = World::new();
        named(&mut world, "A/Child", 1.0, None);
        let a = named(&mut world, "A", 2.0, None);
        named(&mut world, "Child", 3.0, Some(a));
        let b = named(&mut world, "B", 4.0, None);
        named(&mut world, "Child", 5.0, Some(b));

        let state = serde_json::to_value(GameState::of(&world)).unwrap();

        assert_eq!(state["positions"]["B/Child"], json!([9.0, 0.0, 0.0]));
        assert_eq!(state["positions"]["A/Child"], json!(null));
        assert_eq!(state["duplicates"], json!({ "A/Child": 2 }));
    }

    #[test]
    fn a_name_with_no_value_in_the_state_does_not_change_the_key_of_another_entity() {
        let mut world = World::new();
        named(&mut world, "Player", 1.0, None);
        let marker = world.spawn();
        world.insert_component(marker, Name("Player".to_owned()));

        let state = serde_json::to_value(GameState::of(&world)).unwrap();

        assert_eq!(state["positions"], json!({ "Player": [1.0, 0.0, 0.0] }));
        assert_eq!(state["duplicates"], json!(null));
    }

    #[test]
    fn a_path_has_the_named_ancestors_with_no_value_and_not_the_unnamed_ones() {
        let mut world = World::new();
        for (stand, x) in [("StandA", 2.0), ("StandB", 3.0)] {
            let top = world.spawn();
            world.insert_component(top, Name(stand.to_owned()));
            let holder = world.spawn();
            world.insert_component(holder, Transform3D::from_xyz(x, 0.0, 0.0));
            phi_scene::set_parent(
                &mut world,
                holder,
                Some(top),
                phi_scene::KeepTransform::Local,
            )
            .unwrap();
            named(&mut world, "Part", 1.0, Some(holder));
        }

        let state = serde_json::to_value(GameState::of(&world)).unwrap();

        assert_eq!(
            state["positions"],
            json!({ "StandA/Part": [3.0, 0.0, 0.0], "StandB/Part": [4.0, 0.0, 0.0] })
        );
    }

    #[test]
    fn the_lights_of_two_parts_with_one_name_have_the_paths_as_keys() {
        let mut world = World::new();
        for (stand, intensity) in [("StandA", 2.0), ("StandB", 3.0)] {
            let parent = named(&mut world, stand, 0.0, None);
            let light = named(&mut world, "Flame", 0.0, Some(parent));
            world.insert_component(light, PointLight::new(Color::WHITE, intensity, 4.0));
        }

        let lights = GameState::of(&world).lights;

        assert_eq!(
            lights,
            [
                ("StandA/Flame".to_owned(), 2.0),
                ("StandB/Flame".to_owned(), 3.0)
            ]
            .into()
        );
    }

    #[test]
    fn the_2d_positions_of_two_parts_with_one_name_have_the_paths_as_keys() {
        let mut world = World::new();
        for (stand, x) in [("StandA", 2.0), ("StandB", 3.0)] {
            let parent = world.spawn();
            world.insert_component(parent, Name(stand.to_owned()));
            world.insert_component(parent, Transform2D::from_xy(x, 0.0));
            let part = world.spawn();
            world.insert_component(part, Name("Part".to_owned()));
            world.insert_component(part, Transform2D::from_xy(0.0, 1.0));
            phi_scene::set_parent(
                &mut world,
                part,
                Some(parent),
                phi_scene::KeepTransform::Local,
            )
            .unwrap();
        }

        let positions = GameState::of(&world).positions2d;

        assert_eq!(positions.get("StandA/Part"), Some(&[2.0, 1.0]));
        assert_eq!(positions.get("StandB/Part"), Some(&[3.0, 1.0]));
    }

    #[test]
    fn a_world_without_an_interface_has_no_texts_and_no_bars() {
        let state = GameState::of(&World::new());

        assert!(state.texts.is_empty());
        assert!(state.bars.is_empty());
    }
}
