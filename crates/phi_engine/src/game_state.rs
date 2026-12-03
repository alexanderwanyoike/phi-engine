use std::collections::BTreeMap;

use phi_core::{Name, Transform3D, World};
use phi_scene::{HudOverlay, PointLight};
use serde::{Deserialize, Serialize};

/// The values of a game that a replay compares between the desktop and a browser. An entity
/// is in the state by its name, so the names that a replay compares must be unique.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    /// The position of each named entity that has a 3D transform.
    pub positions: BTreeMap<String, [f32; 3]>,
    /// The intensity of each named point light.
    pub lights: BTreeMap<String, f32>,
    /// The fill of each HUD bar, in order.
    pub bars: Vec<f32>,
    /// The status text of the HUD.
    pub status: String,
}

impl GameState {
    pub fn of(world: &World) -> Self {
        let mut positions = BTreeMap::new();
        let mut lights = BTreeMap::new();
        for (entity, Name(name)) in world.query::<Name>() {
            if let Some(transform) = world.get_component::<Transform3D>(entity) {
                positions.insert(name.clone(), transform.position.to_array());
            }
            if let Some(light) = world.get_component::<PointLight>(entity) {
                lights.insert(name.clone(), light.intensity);
            }
        }
        let hud = world.get_resource::<HudOverlay>();
        Self {
            positions,
            lights,
            bars: hud
                .map(|hud| hud.bars.iter().map(|bar| bar.fill).collect())
                .unwrap_or_default(),
            status: hud.map(|hud| hud.status_title.clone()).unwrap_or_default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use phi_core::{Color, Name, Transform3D, World};
    use phi_scene::{HudBar, HudOverlay, PointLight};
    use serde_json::json;

    use super::GameState;

    fn bar(fill: f32) -> HudBar {
        HudBar {
            x: 0.0,
            y: 0.0,
            width: 0.1,
            height: 0.1,
            fill,
            color: Color::WHITE,
            bg_color: Color::BLACK,
        }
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
        world.insert_resource(HudOverlay {
            bars: vec![bar(0.25), bar(1.0)],
            status_title: "Night 1 of 3, 1 of 5 lamps".to_owned(),
        });
        world
    }

    #[test]
    fn the_state_has_the_named_positions_and_lights_and_the_hud() {
        let state = GameState::of(&world());

        assert_eq!(
            serde_json::to_value(state).unwrap(),
            json!({
                "positions": { "Lamp1": [4.0, 0.0, 3.0], "Warden": [1.0, 0.7_f32, -2.5] },
                "lights": { "Lamp1": 6.5 },
                "bars": [0.25, 1.0],
                "status": "Night 1 of 3, 1 of 5 lamps",
            })
        );
    }

    #[test]
    fn a_world_without_a_hud_has_no_bars_and_no_status() {
        let state = GameState::of(&World::new());

        assert!(state.bars.is_empty());
        assert_eq!(state.status, "");
    }
}
