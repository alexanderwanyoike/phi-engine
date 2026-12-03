use std::collections::{HashMap, HashSet};

use phi_core::Vec2;
use serde::{Deserialize, Serialize};

use crate::action_map::{InputBinding, InputMap};
use crate::devices::{GamepadAxis, GamepadButton, KeyCode, MouseButton};
use crate::input_device::InputDevice;

/// A stick that moves this far from the centre counts as a press.
const STICK_PRESS: f32 = 0.5;

/// Serializable frame input snapshot passed into scripts and RPC diagnostics.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InputSnapshot {
    pub actions_pressed: HashMap<String, bool>,
    pub actions_just_pressed: HashMap<String, bool>,
    pub actions_just_released: HashMap<String, bool>,
    pub axes: HashMap<String, f32>,
    pub keys_down: Vec<KeyCode>,
    pub mouse_ndc: [f32; 2],
    pub last_device: InputDevice,
}

/// Complete per-frame input state tracking raw hardware devices, previous-frame edges
/// (`just_pressed` / `just_released`), data-driven `InputMap` bindings, and synthetic overrides.
#[derive(Debug, Default)]
pub struct InputState {
    pub map: InputMap,

    keys_down: HashSet<KeyCode>,
    keys_prev: HashSet<KeyCode>,

    mouse_down: HashSet<MouseButton>,
    mouse_prev: HashSet<MouseButton>,
    mouse_ndc: Vec2,

    gamepad_buttons_down: HashSet<GamepadButton>,
    gamepad_buttons_prev: HashSet<GamepadButton>,
    gamepad_axes: HashMap<GamepadAxis, f32>,
    /// gilrs reads the gamepads also while the window has no focus, and such a window must
    /// get no input.
    unfocused: bool,
    last_device: InputDevice,

    /// Synthetic overrides injected by automated playtests or RPC/MCP agents (game-agnostic!).
    synthetic_actions: HashMap<String, bool>,
    synthetic_axes: HashMap<String, f32>,

    actions_curr: HashMap<String, bool>,
    actions_prev: HashMap<String, bool>,
    axes_curr: HashMap<String, f32>,

    /// Actions and axes that read as released until the player releases them.
    held_back_actions: HashSet<String>,
    held_back_axes: HashSet<String>,
}

impl InputState {
    pub fn with_map(map: InputMap) -> Self {
        Self {
            map,
            ..Default::default()
        }
    }

    // --- Hardware event ingestion ---

    pub fn set_key(&mut self, key: KeyCode, pressed: bool) {
        if pressed {
            self.keys_down.insert(key);
            self.last_device = InputDevice::Keyboard;
        } else {
            self.keys_down.remove(&key);
        }
    }

    pub fn set_mouse_button(&mut self, button: MouseButton, pressed: bool) {
        if pressed {
            self.mouse_down.insert(button);
            self.last_device = InputDevice::Mouse;
        } else {
            self.mouse_down.remove(&button);
        }
    }

    /// The mouse position in normalized device coordinates: -1 to 1, with +y up.
    pub fn set_mouse_ndc(&mut self, ndc: Vec2) {
        if ndc != self.mouse_ndc {
            self.last_device = InputDevice::Mouse;
        }
        self.mouse_ndc = ndc;
    }

    /// Without the focus, the window gets no key or button release, so this releases all
    /// keys and buttons, and the gamepad state stays empty until the focus comes back.
    pub fn set_focused(&mut self, focused: bool) {
        self.unfocused = !focused;
        if self.unfocused {
            self.keys_down.clear();
            self.mouse_down.clear();
            self.gamepad_buttons_down.clear();
            self.gamepad_axes.clear();
        }
    }

    pub fn set_gamepad_state(
        &mut self,
        buttons: HashSet<GamepadButton>,
        axes: HashMap<GamepadAxis, f32>,
    ) {
        if self.unfocused {
            return;
        }
        let new_press = buttons
            .iter()
            .any(|button| !self.gamepad_buttons_down.contains(button));
        let new_tilt = axes.iter().any(|(axis, value)| {
            value.abs() >= STICK_PRESS && self.gamepad_axis(*axis).abs() < STICK_PRESS
        });
        if new_press || new_tilt {
            self.last_device = InputDevice::Gamepad;
        }
        self.gamepad_buttons_down = buttons;
        self.gamepad_axes = axes;
    }

    // --- Synthetic playtest overrides (works with any game's custom action/axis names) ---

    pub fn set_synthetic_action(&mut self, name: impl Into<String>, pressed: bool) {
        self.synthetic_actions.insert(name.into(), pressed);
    }

    pub fn set_synthetic_axis(&mut self, name: impl Into<String>, value: f32) {
        self.synthetic_axes
            .insert(name.into(), value.clamp(-1.0, 1.0));
    }

    pub fn clear_synthetic(&mut self) {
        self.synthetic_actions.clear();
        self.synthetic_axes.clear();
    }

    // --- Raw queries ---

    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.keys_down.contains(&key)
    }

    pub fn is_key_just_pressed(&self, key: KeyCode) -> bool {
        self.keys_down.contains(&key) && !self.keys_prev.contains(&key)
    }

    pub fn is_key_just_released(&self, key: KeyCode) -> bool {
        !self.keys_down.contains(&key) && self.keys_prev.contains(&key)
    }

    pub fn is_mouse_down(&self, btn: MouseButton) -> bool {
        self.mouse_down.contains(&btn)
    }

    pub fn is_mouse_just_pressed(&self, btn: MouseButton) -> bool {
        self.mouse_down.contains(&btn) && !self.mouse_prev.contains(&btn)
    }

    pub fn is_mouse_just_released(&self, btn: MouseButton) -> bool {
        !self.mouse_down.contains(&btn) && self.mouse_prev.contains(&btn)
    }

    pub fn mouse_ndc(&self) -> Vec2 {
        self.mouse_ndc
    }

    pub fn gamepad_axis(&self, axis: GamepadAxis) -> f32 {
        self.gamepad_axes.get(&axis).copied().unwrap_or(0.0)
    }

    // --- Data-driven Action & Axis queries ---

    pub fn is_action_pressed(&self, action: &str) -> bool {
        self.actions_curr.get(action).copied().unwrap_or(false)
    }

    pub fn is_action_just_pressed(&self, action: &str) -> bool {
        self.is_action_pressed(action) && !self.actions_prev.get(action).copied().unwrap_or(false)
    }

    pub fn is_action_just_released(&self, action: &str) -> bool {
        !self.is_action_pressed(action) && self.actions_prev.get(action).copied().unwrap_or(false)
    }

    pub fn axis(&self, name: &str) -> f32 {
        self.axes_curr.get(name).copied().unwrap_or(0.0)
    }

    pub fn vector(&self, axis_x: &str, axis_y: &str) -> Vec2 {
        let v = Vec2::new(self.axis(axis_x), self.axis(axis_y));
        if v.length_squared() > 1.0 {
            v.normalize()
        } else {
            v
        }
    }

    fn is_binding_down(&self, binding: &InputBinding) -> bool {
        match binding {
            InputBinding::Key(k) => self.keys_down.contains(k),
            InputBinding::Mouse(m) => self.mouse_down.contains(m),
            InputBinding::Gamepad(g) => self.gamepad_buttons_down.contains(g),
            InputBinding::GamepadStick(direction) => {
                // A diagonal stick presses only the direction of its larger axis, so that one
                // move of the stick moves a menu focus one way.
                let (axis, sign) = direction.axis();
                let value = self.gamepad_axis(axis);
                value * sign >= STICK_PRESS
                    && value.abs() >= self.gamepad_axis(direction.cross_axis()).abs()
            }
        }
    }

    /// Evaluates all mapped actions and axes from current hardware & synthetic state.
    /// Must be called once per frame during `Stage::PreUpdate`.
    pub fn evaluate_frame(&mut self) {
        self.actions_prev = self.actions_curr.clone();
        self.actions_curr.clear();

        for (name, bindings) in &self.map.actions {
            let down = self
                .synthetic_actions
                .get(name)
                .copied()
                .unwrap_or_else(|| bindings.iter().any(|b| self.is_binding_down(b)));
            self.actions_curr.insert(name.clone(), down);
        }
        // Also expose synthetic actions even if not pre-declared in map
        for (name, &down) in &self.synthetic_actions {
            self.actions_curr.entry(name.clone()).or_insert(down);
        }

        self.axes_curr.clear();
        for (name, cfg) in &self.map.axes {
            let val = if let Some(&override_val) = self.synthetic_axes.get(name) {
                override_val
            } else {
                let mut digital = 0.0f32;
                if cfg.positive.iter().any(|b| self.is_binding_down(b)) {
                    digital += 1.0;
                }
                if cfg.negative.iter().any(|b| self.is_binding_down(b)) {
                    digital -= 1.0;
                }
                let analog = cfg
                    .gamepad_axis
                    .map(|ax| {
                        let raw = self.gamepad_axis(ax);
                        if raw.abs() >= cfg.deadzone {
                            raw
                        } else {
                            0.0
                        }
                    })
                    .unwrap_or(0.0);
                (digital + analog).clamp(-1.0, 1.0)
            };
            self.axes_curr.insert(name.clone(), val);
        }
        for (name, &val) in &self.synthetic_axes {
            self.axes_curr.entry(name.clone()).or_insert(val);
        }

        keep_held_back(&mut self.held_back_actions, &mut self.actions_curr, false);
        keep_held_back(&mut self.held_back_axes, &mut self.axes_curr, 0.0);
    }

    /// Hides each action and axis of this frame that the player holds, except the named
    /// actions. A hidden action reads as released until the player releases it, so the press
    /// that closes a menu does not also act in the game. Call it after `evaluate_frame`.
    pub fn hold_back_actions(&mut self, except: &[&str]) {
        let held = |name: &str| !except.contains(&name);
        hold_back(
            &mut self.held_back_actions,
            &mut self.actions_curr,
            false,
            held,
        );
        hold_back(&mut self.held_back_axes, &mut self.axes_curr, 0.0, |_| true);
    }

    /// Commits current raw hardware states to previous-frame buffers at end of frame (`PostUpdate`).
    pub fn end_frame(&mut self) {
        self.keys_prev = self.keys_down.clone();
        self.mouse_prev = self.mouse_down.clone();
        self.gamepad_buttons_prev = self.gamepad_buttons_down.clone();
    }

    pub fn snapshot(&self) -> InputSnapshot {
        let mut actions_just_pressed = HashMap::new();
        let mut actions_just_released = HashMap::new();
        for name in self.actions_curr.keys() {
            actions_just_pressed.insert(name.clone(), self.is_action_just_pressed(name));
            actions_just_released.insert(name.clone(), self.is_action_just_released(name));
        }
        InputSnapshot {
            actions_pressed: self.actions_curr.clone(),
            actions_just_pressed,
            actions_just_released,
            axes: self.axes_curr.clone(),
            keys_down: self.keys_down.iter().copied().collect(),
            mouse_ndc: [self.mouse_ndc.x, self.mouse_ndc.y],
            last_device: self.last_device,
        }
    }
}

/// Hides each named value that is not released and that `held` accepts.
fn hold_back<T: Copy + PartialEq>(
    held_back: &mut HashSet<String>,
    values: &mut HashMap<String, T>,
    released: T,
    held: impl Fn(&str) -> bool,
) {
    for (name, value) in values.iter_mut() {
        if *value != released && held(name) {
            *value = released;
            held_back.insert(name.clone());
        }
    }
}

/// Keeps each held back value hidden while it is not released, and forgets the released ones.
fn keep_held_back<T: Copy + PartialEq>(
    held_back: &mut HashSet<String>,
    values: &mut HashMap<String, T>,
    released: T,
) {
    held_back.retain(|name| match values.get_mut(name) {
        Some(value) if *value != released => {
            *value = released;
            true
        }
        _ => false,
    });
}
