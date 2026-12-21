use std::collections::BTreeMap;

use phi_core::{Name, World};
use phi_scene::{world_transform_2d, world_transform_3d, ChildOf, PointLight};
use phi_ui::{ElementId, ElementProps, UiTree};
use serde::{Deserialize, Serialize};

/// The values of a game that a replay compares between the desktop and a browser. An entity
/// is in the state by its name, so the names that a replay compares must be unique.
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
}

impl GameState {
    pub fn of(world: &World) -> Self {
        let mut state = Self::default();
        for (entity, Name(name)) in world.query::<Name>() {
            if let Some(transform) = world_transform_3d(world, entity) {
                state
                    .positions
                    .insert(name.clone(), transform.0.translation.to_array());
                if world.get_component::<ChildOf>(entity).is_some() {
                    state
                        .world_transforms3d
                        .insert(name.clone(), transform.0.to_cols_array());
                }
            }
            if let Some(transform) = world_transform_2d(world, entity) {
                let [x, y] = transform.affine.translation.to_array();
                state.positions.entry(name.clone()).or_insert([x, y, 0.0]);
                state
                    .positions2d
                    .insert(name.clone(), transform.affine.translation.to_array());
            }
            if let Some(light) = world.get_component::<PointLight>(entity) {
                state.lights.insert(name.clone(), light.intensity);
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

    #[test]
    fn a_world_without_an_interface_has_no_texts_and_no_bars() {
        let state = GameState::of(&World::new());

        assert!(state.texts.is_empty());
        assert!(state.bars.is_empty());
    }
}
