//! Unified keyboard, mouse, gamepad (gilrs/Web), and synthetic agent playtesting input plugin.

use std::collections::HashSet;

use phi_core::{App, Plugin, Stage, Vec2};
use serde::{Deserialize, Serialize};

/// Engine-owned platform-independent key codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeyCode {
    W,
    A,
    S,
    D,
    Up,
    Down,
    Left,
    Right,
    Space,
    Shift,
    Enter,
    Escape,
    R,
    Plus,
    Minus,
}

/// High-level action state consumed by games and TypeScript scripts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct ActionState {
    pub move_x: f32,
    pub move_y: f32,
    pub fire: bool,
    pub dash: bool,
    pub aim_x: f32,
    pub aim_y: f32,
}

/// Optional synthetic input injected by MCP agents or automated playtests.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct SyntheticInput {
    pub active: bool,
    pub move_x: f32,
    pub move_y: f32,
    pub fire: bool,
    pub dash: bool,
    pub aim_x: f32,
    pub aim_y: f32,
}

#[derive(Debug, Default)]
pub struct InputState {
    pressed_keys: HashSet<KeyCode>,
    pub mouse_ndc: Vec2,
    pub mouse_left: bool,
    pub mouse_right: bool,
    pub gamepad_move: Vec2,
    pub gamepad_aim: Vec2,
    pub gamepad_fire: bool,
    pub gamepad_dash: bool,
    pub synthetic: SyntheticInput,
    pub actions: ActionState,
}

impl InputState {
    pub fn set_key(&mut self, key: KeyCode, pressed: bool) {
        if pressed {
            self.pressed_keys.insert(key);
        } else {
            self.pressed_keys.remove(&key);
        }
    }

    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.pressed_keys.contains(&key)
    }

    pub fn inject_synthetic(&mut self, input: SyntheticInput) {
        self.synthetic = input;
        self.recompute_actions();
    }

    pub fn clear_synthetic(&mut self) {
        self.synthetic = SyntheticInput::default();
        self.recompute_actions();
    }

    pub fn recompute_actions(&mut self) {
        if self.synthetic.active {
            self.actions = ActionState {
                move_x: self.synthetic.move_x.clamp(-1.0, 1.0),
                move_y: self.synthetic.move_y.clamp(-1.0, 1.0),
                fire: self.synthetic.fire,
                dash: self.synthetic.dash,
                aim_x: self.synthetic.aim_x,
                aim_y: self.synthetic.aim_y,
            };
            return;
        }

        let mut mx = 0.0f32;
        let mut my = 0.0f32;
        if self.is_key_down(KeyCode::A) || self.is_key_down(KeyCode::Left) {
            mx -= 1.0;
        }
        if self.is_key_down(KeyCode::D) || self.is_key_down(KeyCode::Right) {
            mx += 1.0;
        }
        if self.is_key_down(KeyCode::W) || self.is_key_down(KeyCode::Up) {
            my += 1.0;
        }
        if self.is_key_down(KeyCode::S) || self.is_key_down(KeyCode::Down) {
            my -= 1.0;
        }

        let mut move_vec = Vec2::new(mx, my) + self.gamepad_move;
        if move_vec.length_squared() > 1.0 {
            move_vec = move_vec.normalize();
        }

        let aim = if self.gamepad_aim.length_squared() > 0.04 {
            self.gamepad_aim.normalize()
        } else if self.mouse_ndc.length_squared() > 0.001 {
            self.mouse_ndc.normalize()
        } else if move_vec.length_squared() > 0.04 {
            move_vec.normalize()
        } else {
            Vec2::X
        };

        self.actions = ActionState {
            move_x: move_vec.x,
            move_y: move_vec.y,
            fire: self.mouse_left || self.is_key_down(KeyCode::Space) || self.gamepad_fire,
            dash: self.mouse_right || self.is_key_down(KeyCode::Shift) || self.gamepad_dash,
            aim_x: aim.x,
            aim_y: aim.y,
        };
    }
}

#[cfg(not(target_arch = "wasm32"))]
struct GamepadBackend {
    gilrs: Option<gilrs::Gilrs>,
}

#[cfg(not(target_arch = "wasm32"))]
impl GamepadBackend {
    fn new() -> Self {
        match gilrs::Gilrs::new() {
            Ok(g) => {
                tracing::info!("Gamepad backend (gilrs) initialized");
                Self { gilrs: Some(g) }
            }
            Err(err) => {
                tracing::debug!(%err, "No gamepad backend available; running keyboard/synthetic only");
                Self { gilrs: None }
            }
        }
    }

    fn poll(&mut self, input: &mut InputState) {
        let Some(gilrs) = self.gilrs.as_mut() else {
            return;
        };
        while let Some(_ev) = gilrs.next_event() {}

        let mut move_vec = Vec2::ZERO;
        let mut aim_vec = Vec2::ZERO;
        let mut fire = false;
        let mut dash = false;

        for (_id, gamepad) in gilrs.gamepads() {
            if !gamepad.is_connected() {
                continue;
            }
            let lx = gamepad.value(gilrs::Axis::LeftStickX);
            let ly = gamepad.value(gilrs::Axis::LeftStickY);
            if lx.abs() > 0.15 || ly.abs() > 0.15 {
                move_vec = Vec2::new(lx, ly);
            }
            let rx = gamepad.value(gilrs::Axis::RightStickX);
            let ry = gamepad.value(gilrs::Axis::RightStickY);
            if rx.abs() > 0.2 || ry.abs() > 0.2 {
                aim_vec = Vec2::new(rx, ry);
            }
            fire |= gamepad.is_pressed(gilrs::Button::South)
                || gamepad.is_pressed(gilrs::Button::RightTrigger2);
            dash |= gamepad.is_pressed(gilrs::Button::East)
                || gamepad.is_pressed(gilrs::Button::LeftTrigger2);
        }

        input.gamepad_move = move_vec;
        input.gamepad_aim = aim_vec;
        input.gamepad_fire = fire;
        input.gamepad_dash = dash;
    }
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn name(&self) -> &'static str {
        "phi_input"
    }

    fn build(&self, app: &mut App) {
        app.insert_resource(InputState::default());

        #[cfg(not(target_arch = "wasm32"))]
        {
            app.insert_resource(GamepadBackend::new());
            app.add_system(Stage::PreUpdate, |world| {
                let mut backend = world.remove_resource::<GamepadBackend>();
                if let (Some(b), Some(input)) =
                    (backend.as_mut(), world.get_resource_mut::<InputState>())
                {
                    b.poll(input);
                    input.recompute_actions();
                }
                if let Some(b) = backend {
                    world.insert_resource(b);
                }
            });
        }

        #[cfg(target_arch = "wasm32")]
        {
            app.add_system(Stage::PreUpdate, |world| {
                if let Some(input) = world.get_resource_mut::<InputState>() {
                    input.recompute_actions();
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_input_overrides_keyboard() {
        let mut input = InputState::default();
        input.set_key(KeyCode::D, true);
        input.recompute_actions();
        assert!(input.actions.move_x > 0.9);

        input.inject_synthetic(SyntheticInput {
            active: true,
            move_x: -1.0,
            move_y: 0.5,
            fire: true,
            dash: false,
            aim_x: 0.0,
            aim_y: 1.0,
        });
        assert_eq!(input.actions.move_x, -1.0);
        assert!(input.actions.fire);
    }
}
