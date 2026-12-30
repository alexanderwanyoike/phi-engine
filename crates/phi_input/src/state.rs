use std::collections::{BTreeMap, HashMap, HashSet};

use phi_core::Vec2;

use crate::action_map::{AxisConfig, InputBinding, InputMap};
use crate::button_record::ButtonRecord;
use crate::button_states::ButtonStates;
use crate::devices::{GamepadAxis, GamepadButton, KeyCode, MouseButton};
use crate::fixed_step_input::FixedStepInput;
use crate::input_device::InputDevice;
use crate::input_phase::InputPhase;
use crate::input_snapshot::InputSnapshot;
use crate::synthetic_actions::SyntheticActions;

/// A stick that moves this far from the centre counts as a press.
pub(crate) const STICK_PRESS: f32 = 0.5;

/// Complete per-frame input state tracking raw hardware devices, previous-frame edges
/// (`just_pressed` / `just_released`), data-driven `InputMap` bindings, and synthetic overrides.
#[derive(Debug, Default)]
pub struct InputState {
    pub map: InputMap,

    keys: ButtonStates<KeyCode>,
    mouse_buttons: ButtonStates<MouseButton>,
    mouse_ndc: Vec2,
    mouse_moves: u64,
    /// The mouse movement since the last frame, which the next frame takes.
    incoming_mouse_delta: Vec2,
    mouse_delta: Vec2,
    gamepad_buttons: ButtonStates<GamepadButton>,
    gamepad_axes: HashMap<GamepadAxis, f32>,
    /// gilrs reads the gamepads also while the window has no focus, and such a window must
    /// get no input.
    unfocused: bool,
    /// The next gamepad state is the first one after the focus came back, so it shows the
    /// buttons that the player already held.
    gamepad_shows_held: bool,
    last_device: InputDevice,

    synthetic_actions: SyntheticActions,
    synthetic_axes: HashMap<String, f32>,

    actions_curr: HashMap<String, bool>,
    actions_prev: HashMap<String, bool>,
    axes_curr: HashMap<String, f32>,

    /// Actions and axes that read as released until the player releases them.
    held_back_actions: HashSet<String>,
    held_back_axes: HashSet<String>,
    // Bit offsets of presses already queued when input was held back.
    queued_held_back_actions: HashMap<String, u8>,
    queued_held_back_axes: HashMap<String, u8>,
    drop_mouse_next_frame: bool,

    fixed_steps: FixedStepInput,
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
            self.last_device = InputDevice::Keyboard;
        }
        self.keys.set(key, pressed);
    }

    pub fn set_mouse_button(&mut self, button: MouseButton, pressed: bool) {
        if pressed {
            self.last_device = InputDevice::Mouse;
        }
        self.mouse_buttons.set(button, pressed);
    }

    /// Tells that the player held the key when the window got the focus. That is not a press, so
    /// the key counts only after its release and a new press.
    pub fn ignore_held_key(&mut self, key: KeyCode) {
        self.keys.ignore_until_release(key);
    }

    /// The mouse position in normalized device coordinates: -1 to 1, with +y up.
    pub fn set_mouse_ndc(&mut self, ndc: Vec2) {
        if ndc != self.mouse_ndc {
            self.last_device = InputDevice::Mouse;
            self.mouse_moves += 1;
        }
        self.mouse_ndc = ndc;
    }

    /// The position of a mouse that did not move. The window gives it when the pointer enters
    /// the window, and when the window changes its size or its place under the pointer.
    pub fn place_mouse_ndc(&mut self, ndc: Vec2) {
        self.mouse_ndc = ndc;
    }

    /// Adds the movement of the mouse device, in pixels with +y down. A window without the
    /// focus gets no device movement.
    pub fn add_mouse_motion(&mut self, delta: Vec2) {
        if !self.unfocused {
            self.add_synthetic_mouse_motion(delta);
        }
    }

    /// Without the focus, the window gets no key or button release, so this releases all
    /// keys and buttons, and the gamepad state stays empty until the focus comes back.
    pub fn set_focused(&mut self, focused: bool) {
        self.gamepad_shows_held |= self.unfocused && focused;
        self.unfocused = !focused;
        if self.unfocused {
            self.keys.release_all();
            self.mouse_buttons.release_all();
            self.gamepad_buttons.release_all();
            self.gamepad_axes.clear();
        }
    }

    pub fn is_focused(&self) -> bool {
        !self.unfocused
    }

    pub fn set_gamepad_state(
        &mut self,
        buttons: HashSet<GamepadButton>,
        axes: HashMap<GamepadAxis, f32>,
    ) {
        if self.unfocused {
            return;
        }
        if std::mem::take(&mut self.gamepad_shows_held) {
            for button in &buttons {
                self.gamepad_buttons.ignore_until_release(*button);
            }
        }
        let new_press = buttons
            .iter()
            .any(|button| self.gamepad_buttons.is_new_press(button));
        let new_tilt = axes.iter().any(|(axis, value)| {
            value.abs() >= STICK_PRESS && self.gamepad_axis(*axis).abs() < STICK_PRESS
        });
        if new_press || new_tilt {
            self.last_device = InputDevice::Gamepad;
        }
        self.gamepad_buttons.set_all(&buttons);
        self.gamepad_axes = axes;
    }

    /// The state after a gamepad event that waited since the last frame. The newest state of the
    /// frame comes after it, with `set_gamepad_state`.
    ///
    /// After the focus comes back, only the newest state tells which buttons the player holds.
    /// The events before it are from the time without the focus, so they do not count.
    pub(crate) fn set_waiting_gamepad_state(
        &mut self,
        buttons: HashSet<GamepadButton>,
        axes: HashMap<GamepadAxis, f32>,
    ) {
        if self.gamepad_shows_held {
            return;
        }
        self.set_gamepad_state(buttons, axes);
    }

    // --- Synthetic playtest overrides (works with any game's custom action/axis names) ---

    pub fn set_synthetic_action(&mut self, name: impl Into<String>, pressed: bool) {
        self.synthetic_actions.set(name.into(), pressed);
    }

    pub fn set_synthetic_axis(&mut self, name: impl Into<String>, value: f32) {
        self.synthetic_axes
            .insert(name.into(), value.clamp(-1.0, 1.0));
    }

    /// Adds mouse movement from a replay or a test, in pixels with +y down. The movement counts
    /// also without the focus, so that an agent can move the camera of a game in a background
    /// window.
    pub fn add_synthetic_mouse_motion(&mut self, delta: Vec2) {
        if delta != Vec2::ZERO {
            self.last_device = InputDevice::Mouse;
        }
        self.incoming_mouse_delta += delta;
    }

    /// Removes synthetic action and axis overrides, also the changes that wait for the next frames.
    /// Additive mouse movement that waits for the next frame is not an override.
    pub fn clear_synthetic(&mut self) {
        self.synthetic_actions.clear();
        self.synthetic_axes.clear();
    }

    // --- Raw queries ---

    pub fn is_key_down(&self, key: KeyCode) -> bool {
        self.keys.is_down(&key)
    }

    pub fn is_key_just_pressed(&self, key: KeyCode) -> bool {
        self.keys.is_just_pressed(&key)
    }

    pub fn is_key_just_released(&self, key: KeyCode) -> bool {
        self.keys.is_just_released(&key)
    }

    pub fn is_mouse_down(&self, btn: MouseButton) -> bool {
        self.mouse_buttons.is_down(&btn)
    }

    pub fn is_mouse_just_pressed(&self, btn: MouseButton) -> bool {
        self.mouse_buttons.is_just_pressed(&btn)
    }

    pub fn is_mouse_just_released(&self, btn: MouseButton) -> bool {
        self.mouse_buttons.is_just_released(&btn)
    }

    pub fn mouse_ndc(&self) -> Vec2 {
        self.mouse_ndc
    }

    /// The number of moves of the mouse. A new place of a mouse that did not move is not a move,
    /// so a system that compares this number with the number of its last frame sees only the
    /// moves of the player.
    pub fn mouse_moves(&self) -> u64 {
        self.mouse_moves
    }

    /// The mouse movement of this frame, in pixels with +y down.
    pub fn mouse_delta(&self) -> Vec2 {
        self.mouse_delta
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
            InputBinding::Key(k) => self.keys.is_down(k),
            InputBinding::Mouse(m) => self.mouse_buttons.is_down(m),
            InputBinding::Gamepad(g) => self.gamepad_buttons.is_down(g),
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

    fn action_level(&self, name: &str, bindings: &[InputBinding]) -> bool {
        self.synthetic_actions
            .get(name)
            .unwrap_or_else(|| bindings.iter().any(|binding| self.is_binding_down(binding)))
    }

    fn axis_level(&self, name: &str, config: &AxisConfig) -> f32 {
        if let Some(&value) = self.synthetic_axes.get(name) {
            return value;
        }
        let mut digital = 0.0f32;
        if config
            .positive
            .iter()
            .any(|binding| self.is_binding_down(binding))
        {
            digital += 1.0;
        }
        if config
            .negative
            .iter()
            .any(|binding| self.is_binding_down(binding))
        {
            digital -= 1.0;
        }
        let analog = config
            .gamepad_axis
            .map(|axis| {
                let raw = self.gamepad_axis(axis);
                if raw.abs() >= config.deadzone {
                    if config.invert_gamepad_axis {
                        -raw
                    } else {
                        raw
                    }
                } else {
                    0.0
                }
            })
            .unwrap_or(0.0);
        (digital + analog).clamp(-1.0, 1.0)
    }

    fn binding_waiting_press_frames(&self, binding: &InputBinding) -> u8 {
        match binding {
            InputBinding::Key(key) => self.keys.waiting_press_frames(key),
            InputBinding::Mouse(button) => self.mouse_buttons.waiting_press_frames(button),
            InputBinding::Gamepad(button) => self.gamepad_buttons.waiting_press_frames(button),
            InputBinding::GamepadStick(_) => 0,
        }
    }

    fn waiting_action_presses(&self) -> HashMap<String, u8> {
        let hardware = self.map.actions.iter().filter_map(|(name, bindings)| {
            if self.synthetic_actions.get(name).is_some() {
                return None;
            }
            let frames = bindings.iter().fold(0, |frames, binding| {
                frames | self.binding_waiting_press_frames(binding)
            });
            (frames != 0).then(|| (name.clone(), frames))
        });
        hardware
            .chain(
                self.synthetic_actions
                    .waiting_presses()
                    .map(|(name, frames)| (name.clone(), frames)),
            )
            .collect()
    }

    fn waiting_axis_presses(&self) -> HashMap<String, u8> {
        self.map
            .axes
            .iter()
            .filter_map(|(name, config)| {
                if self.synthetic_axes.contains_key(name) {
                    return None;
                }
                let frames = config
                    .positive
                    .iter()
                    .chain(&config.negative)
                    .fold(0, |frames, binding| {
                        frames | self.binding_waiting_press_frames(binding)
                    });
                (frames != 0).then(|| (name.clone(), frames))
            })
            .collect()
    }

    /// Evaluates all mapped actions and axes from current hardware & synthetic state.
    /// Must be called once per frame during `Stage::PreUpdate`, for a frame that starts while
    /// the game runs.
    pub fn evaluate_frame(&mut self) {
        self.fixed_steps.start_frame();
        self.mouse_delta = std::mem::take(&mut self.incoming_mouse_delta);
        self.actions_prev = self.actions_curr.clone();
        self.actions_curr.clear();

        for (name, bindings) in &self.map.actions {
            let down = self.action_level(name, bindings);
            self.actions_curr.insert(name.clone(), down);
        }
        // Also expose synthetic actions even if not pre-declared in map
        for (name, down) in self.synthetic_actions.iter() {
            self.actions_curr.entry(name.clone()).or_insert(down);
        }

        self.axes_curr.clear();
        for (name, cfg) in &self.map.axes {
            let val = self.axis_level(name, cfg);
            self.axes_curr.insert(name.clone(), val);
        }
        for (name, &val) in &self.synthetic_axes {
            self.axes_curr.entry(name.clone()).or_insert(val);
        }

        keep_held_back(&mut self.held_back_actions, &mut self.actions_curr, false);
        keep_held_back(&mut self.held_back_axes, &mut self.axes_curr, 0.0);
        hold_back_queued(
            &mut self.queued_held_back_actions,
            &mut self.held_back_actions,
            &mut self.actions_curr,
            false,
        );
        hold_back_queued(
            &mut self.queued_held_back_axes,
            &mut self.held_back_axes,
            &mut self.axes_curr,
            0.0,
        );
        if std::mem::take(&mut self.drop_mouse_next_frame) {
            self.mouse_delta = Vec2::ZERO;
            self.fixed_steps.hold_back_mouse();
        }
    }

    /// A host records the triggering press first, then holds back the input already present.
    pub fn hold_back_next_frame(&mut self) {
        let actions: Vec<_> = self
            .map
            .actions
            .iter()
            .filter(|(name, bindings)| self.action_level(name, bindings))
            .map(|(name, _)| name.clone())
            .collect();
        self.held_back_actions.extend(actions);
        self.held_back_actions.extend(
            self.synthetic_actions
                .iter()
                .filter(|(_, down)| *down)
                .map(|(name, _)| name.clone()),
        );
        let axes: Vec<_> = self
            .map
            .axes
            .iter()
            .filter(|(name, config)| self.axis_level(name, config) != 0.0)
            .map(|(name, _)| name.clone())
            .collect();
        self.held_back_axes.extend(axes);
        self.held_back_axes.extend(
            self.synthetic_axes
                .iter()
                .filter(|(_, value)| **value != 0.0)
                .map(|(name, _)| name.clone()),
        );

        // The current raw levels still have one frame to show before the queued ones.
        let waiting_actions = self.waiting_action_presses();
        queue_hold_back(
            &mut self.queued_held_back_actions,
            waiting_actions
                .into_iter()
                .map(|(name, frames)| (name, frames << 1)),
        );
        let waiting_axes = self.waiting_axis_presses();
        queue_hold_back(
            &mut self.queued_held_back_axes,
            waiting_axes
                .into_iter()
                .map(|(name, frames)| (name, frames << 1)),
        );
        self.drop_mouse_next_frame = true;
    }

    /// Hides each action and axis of this frame that the player holds, except the named
    /// actions. A hidden action reads as released until the player releases it, so the press
    /// that closes a menu does not also act in the game. It also drops the mouse movement of
    /// this frame and of the fixed steps. Call it after `evaluate_frame`.
    pub fn hold_back_actions(&mut self, except: &[&str]) {
        self.mouse_delta = Vec2::ZERO;
        self.fixed_steps.hold_back_mouse();
        let held = |name: &str| !except.contains(&name);
        hold_back(
            &mut self.held_back_actions,
            &mut self.actions_curr,
            false,
            held,
        );
        hold_back(&mut self.held_back_axes, &mut self.axes_curr, 0.0, |_| true);
        // The press that closed a menu or started a cursor lock can wait behind a release.
        let waiting_actions = self.waiting_action_presses();
        queue_hold_back(
            &mut self.queued_held_back_actions,
            waiting_actions.into_iter().filter(|(name, _)| held(name)),
        );
        let waiting_axes = self.waiting_axis_presses();
        queue_hold_back(&mut self.queued_held_back_axes, waiting_axes);
    }

    /// Evaluates the frame as `evaluate_frame` does, for a frame that starts while the game is
    /// paused. The frame has no mouse movement, and no fixed step gets the action and key levels
    /// of this frame.
    pub fn evaluate_paused_frame(&mut self) {
        self.evaluate_frame();
        self.mouse_delta = Vec2::ZERO;
        self.fixed_steps.skip_frame();
    }

    /// Keeps this frame as the last frame, and shows the next waiting change of each button.
    /// Call it at the end of each frame (`PostUpdate`). If the frame had no fixed step, the
    /// next fixed step gets the action and key levels of this frame, unless the frame started
    /// paused.
    pub fn end_frame(&mut self) {
        self.collect_frame_levels();
        self.keys.end_update();
        self.mouse_buttons.end_update();
        self.gamepad_buttons.end_update();
        self.synthetic_actions.end_frame();
    }

    // --- Fixed steps ---

    /// Starts a fixed step. The first fixed step of a frame takes the action and key levels of
    /// the frame, and all the mouse movement that no step took yet. Each fixed step shows at
    /// most one change of a button, and records the step of each press and release that it
    /// shows. Call it at the start of each fixed step (`FixedUpdate`), before the systems that
    /// read the input.
    pub fn begin_fixed_step(&mut self) {
        self.collect_frame_levels();
        self.fixed_steps.begin();
    }

    /// The number of the last fixed step. The first fixed step is 1.
    pub fn step(&self) -> u64 {
        self.fixed_steps.step()
    }

    /// The facts of an action in the last fixed step. They are for the fixed step view of the
    /// input snapshot, so that `onFixedUpdate` sees each press and release once.
    pub fn step_action(&self, action: &str) -> ButtonRecord {
        self.fixed_steps.action(action)
    }

    /// The facts of a key in the last fixed step. They are for the fixed step view of the input
    /// snapshot, so that `onFixedUpdate` sees each press and release once.
    pub fn step_key(&self, key: KeyCode) -> ButtonRecord {
        self.fixed_steps.key(key)
    }

    /// The mouse movement of the last fixed step, in pixels with +y down.
    pub fn step_mouse_delta(&self) -> Vec2 {
        self.fixed_steps.mouse_delta()
    }

    fn collect_frame_levels(&mut self) {
        self.fixed_steps
            .collect(&self.actions_curr, self.keys.down(), self.mouse_delta);
    }

    /// The device and button input in the view of `phase`. Only a pressed button has a record.
    /// Use `InputSnapshot::of` with the world to also read its cursor resource.
    pub fn snapshot(&self, phase: InputPhase) -> InputSnapshot {
        let action_names = self
            .actions_curr
            .keys()
            .chain(self.actions_prev.keys())
            .chain(self.fixed_steps.pressed_actions());
        let actions = action_names.map(|name| {
            let record = phase_record(phase, self.step_action(name), || {
                (
                    self.is_action_pressed(name),
                    self.is_action_just_pressed(name),
                    self.is_action_just_released(name),
                )
            });
            (name.clone(), record)
        });
        let keys = KeyCode::ALL.into_iter().map(|key| {
            let record = phase_record(phase, self.step_key(key), || {
                (
                    self.is_key_down(key),
                    self.is_key_just_pressed(key),
                    self.is_key_just_released(key),
                )
            });
            (key, record)
        });
        InputSnapshot {
            step: self.step(),
            actions: pressed_records(actions),
            keys: pressed_records(keys),
            axes: self.axes_curr.clone(),
            mouse_ndc: self.mouse_ndc.to_array(),
            mouse_delta: self.mouse_delta().to_array(),
            step_mouse_delta: self.step_mouse_delta().to_array(),
            last_device: self.last_device,
            ..InputSnapshot::default()
        }
    }
}

/// The record of a button in `phase`. The frame phase takes `down`, `pressed` and `released`
/// from `frame`, and keeps the press and release steps of the fixed steps.
fn phase_record(
    phase: InputPhase,
    step: ButtonRecord,
    frame: impl FnOnce() -> (bool, bool, bool),
) -> ButtonRecord {
    match phase {
        InputPhase::FixedStep => step,
        InputPhase::Frame => {
            let (down, pressed, released) = frame();
            ButtonRecord {
                down,
                pressed,
                released,
                ..step
            }
        }
    }
}

/// Keeps the records of the buttons that were pressed. A button that was never pressed has the
/// default record.
fn pressed_records<T: Ord>(
    records: impl Iterator<Item = (T, ButtonRecord)>,
) -> BTreeMap<T, ButtonRecord> {
    records
        .filter(|(_, record)| *record != ButtonRecord::default())
        .collect()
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

fn queue_hold_back(
    queued: &mut HashMap<String, u8>,
    waiting: impl IntoIterator<Item = (String, u8)>,
) {
    for (name, frames) in waiting {
        *queued.entry(name).or_default() |= frames;
    }
}

// Only presses already in the queue at hold-back are hidden, not new presses after a release.
fn hold_back_queued<T: Copy + PartialEq>(
    queued: &mut HashMap<String, u8>,
    held_back: &mut HashSet<String>,
    values: &mut HashMap<String, T>,
    released: T,
) {
    queued.retain(|name, frames| {
        if *frames & 1 != 0 {
            if let Some(value) = values.get_mut(name) {
                if *value != released {
                    *value = released;
                    held_back.insert(name.clone());
                }
            }
        }
        *frames >>= 1;
        *frames != 0
    });
}
