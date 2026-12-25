//! The Lampwarden game of the tests, and a careful player.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use glam::Affine3A;
use phi_core::{App, Entity, PauseReason, Tag, Time, Transform3D, Vec2, Vec3};
use phi_engine::asset::AssetServer;
use phi_engine::ui::{Anchor, ElementId, ElementProps, UiFocus, UiLayout, UiRect, UiTree};
use phi_engine::{ReplayInput, RunOptions};
use phi_input::{GamepadButton, InputState, KeyCode, MouseButton};
use phi_scene::{GlobalTransform3D, Particles, ParticlesState, PointLight};
use phi_script::ScriptRuntime;
use phi_ui::UiViewport;

use crate::project::{self, app_in, set_property, GAME_SCENE};
use crate::support::Screen;

/// The length of a frame of the tests. Each frame is one fixed update of the game.
pub const FRAME: f32 = 1.0 / 60.0;
pub const LAMPS: [&str; 5] = ["Lamp1", "Lamp2", "Lamp3", "Lamp4", "Lamp5"];
/// The time that a scene change and the start of the new scene take.
pub const SCENE_CHANGE: f32 = 0.1;
/// The careful player takes two choices as equal when they differ by less than this distance.
const TIE_DISTANCE: f32 = 0.01;
/// The UI action that presses the focused button.
const ACCEPT: &str = "ui_accept";
pub const TITLE_SCENE: &str = "scenes/title.scn";

/// The number of frames in this time.
pub fn frames(seconds: f32) -> u32 {
    (seconds / FRAME).round() as u32
}

/// The device that a test uses to press a button of a menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Device {
    Keyboard,
    Mouse,
    Gamepad,
}

pub struct Game {
    pub app: App,
    /// The synthetic input that the player holds, which each frame gives to the game.
    controls: ReplayInput,
}

impl Game {
    pub fn start() -> Self {
        Self::start_with(|_| {})
    }

    /// Starts with no Glooms, for tests of the other rules.
    pub fn start_without_glooms() -> Self {
        Self::start_with(|app| {
            set_property(app, "Night", "glooms", 0.into());
            set_property(app, "Night", "extraGloomsEachNight", 0.into());
        })
    }

    /// Starts in the game scene, so that the change gets the scene before the scripts start.
    pub fn start_with(change_scene: impl FnOnce(&mut App)) -> Self {
        let mut app = app_in(Some(GAME_SCENE), &RunOptions::default());
        change_scene(&mut app);
        Self::start_app(app)
    }

    /// Starts in the title scene.
    pub fn from_title() -> Self {
        Self::from_title_with(|_| {})
    }

    /// Starts in the title scene after the change, such as a host that can close the game.
    pub fn from_title_with(change: impl FnOnce(&mut App)) -> Self {
        Self::from_title_after(&RunOptions::default(), change)
    }

    /// Starts in the title scene, with the settings of the player in this folder.
    pub fn from_title_in(folder: &Path) -> Self {
        let options = RunOptions {
            saves: Some(folder.to_owned()),
            ..RunOptions::default()
        };
        Self::from_title_after(&options, |_| {})
    }

    fn from_title_after(options: &RunOptions, change: impl FnOnce(&mut App)) -> Self {
        let mut app = app_in(Some(TITLE_SCENE), options);
        change(&mut app);
        Self::start_app(app)
    }

    /// Starts in the entry scene of `phi.toml`, as a player does.
    pub fn from_entry_scene() -> Self {
        Self::start_app(app_in(None, &RunOptions::default()))
    }

    fn start_app(mut app: App) -> Self {
        app.startup();
        let mut game = Self {
            app,
            controls: ReplayInput::default(),
        };
        game.run(FRAME);
        game
    }

    /// Advances the game and fails on the first script error.
    pub fn run(&mut self, seconds: f32) {
        for _ in 0..frames(seconds) {
            self.controls
                .step_fixed(&mut self.app)
                .expect("the replay assets finish loading");
            self.assert_no_script_error();
        }
    }

    /// Moves the time by half a fixed step with no fixed update. Each later frame of `run` then
    /// draws the game at a fixed fraction of 0.5, between two fixed steps.
    pub fn draw_between_steps(&mut self) {
        let half_step = self.app.world.resource_or_default::<Time>().fixed_dt * 0.5;
        self.app.tick(half_step);
        self.assert_no_script_error();
    }

    pub fn assert_no_script_error(&self) {
        let runtime = self.app.world.get_resource::<ScriptRuntime>().unwrap();
        assert!(
            runtime.last_error().is_none(),
            "{:?}",
            runtime.first_error()
        );
    }

    pub fn controls(&self) -> &ReplayInput {
        &self.controls
    }

    pub fn input(&mut self) -> &mut InputState {
        self.app.world.get_resource_mut::<InputState>().unwrap()
    }

    /// Holds the key for one frame, and then releases it for one frame.
    pub fn tap_key(&mut self, key: KeyCode) {
        self.input().set_key(key, true);
        self.run(FRAME);
        self.input().set_key(key, false);
        self.run(FRAME);
    }

    /// Holds the gamepad button for one frame, and then releases it for one frame.
    pub fn tap_gamepad(&mut self, button: GamepadButton) {
        self.input()
            .set_gamepad_state(HashSet::from([button]), HashMap::new());
        self.run(FRAME);
        self.input()
            .set_gamepad_state(HashSet::new(), HashMap::new());
        self.run(FRAME);
    }

    /// Presses the button with this label on the screen: with the arrow keys and Enter, with
    /// a click, or with the D-pad and the south button.
    pub fn press(&mut self, label: &str, device: Device) {
        let target = self
            .button(label)
            .unwrap_or_else(|| panic!("no {label:?} button in {}", self.screen()));
        if device == Device::Mouse {
            self.click(self.rect(target));
            return;
        }
        self.focus(target, device);
        match device {
            Device::Gamepad => self.tap_gamepad(GamepadButton::South),
            _ => self.tap_key(KeyCode::Enter),
        }
    }

    /// The element that has the focus.
    pub fn focused(&self) -> Option<ElementId> {
        self.app.world.get_resource::<UiFocus>().unwrap().focused()
    }

    /// Moves the focus to the element with the arrow keys, or with the D-pad.
    pub fn focus(&mut self, target: ElementId, device: Device) {
        for _ in 0..8 {
            let focused = self.focused();
            if focused == Some(target) {
                break;
            }
            // The focus can be on an element of a layer that the scripts just hid.
            let focused_rect = focused.and_then(|id| self.layout().rect(id));
            let is_below = focused_rect.is_none_or(|rect| self.rect(target).y > rect.y);
            match (device, is_below) {
                (Device::Gamepad, true) => self.tap_gamepad(GamepadButton::DPadDown),
                (Device::Gamepad, false) => self.tap_gamepad(GamepadButton::DPadUp),
                (_, true) => self.tap_key(KeyCode::Down),
                (_, false) => self.tap_key(KeyCode::Up),
            }
        }
        let focused = self.focused();
        assert_eq!(
            focused,
            Some(target),
            "the focus did not get to {:?}",
            self.label(target)
        );
    }

    /// Moves the mouse to the centre of the rectangle, and presses and releases the left button.
    pub fn click(&mut self, rect: UiRect) {
        let viewport = *self.app.world.get_resource::<UiViewport>().unwrap();
        let x = (rect.x + rect.width / 2.0) / viewport.width as f32 * 2.0 - 1.0;
        let y = 1.0 - (rect.y + rect.height / 2.0) / viewport.height as f32 * 2.0;
        self.input().set_mouse_ndc(Vec2::new(x, y));
        self.input().set_mouse_button(MouseButton::Left, true);
        self.run(FRAME);
        self.input().set_mouse_button(MouseButton::Left, false);
        self.run(FRAME);
    }

    /// The button with this label in the visible layers.
    pub fn button(&self, label: &str) -> Option<ElementId> {
        self.control(label, |props| matches!(props, ElementProps::Button(_)))
    }

    /// The slider with this label in the visible layers.
    pub fn slider(&self, label: &str) -> Option<ElementId> {
        self.control(label, |props| matches!(props, ElementProps::Slider(_)))
    }

    /// The value of the slider, from its min to its max.
    pub fn slider_value(&self, slider: ElementId) -> f32 {
        let tree = self.app.world.get_resource::<UiTree>().unwrap();
        match &tree.get(slider).unwrap().props {
            ElementProps::Slider(props) => props.value,
            props => panic!("{slider:?} is not a slider: {props:?}"),
        }
    }

    /// The choice with this label in the visible layers.
    pub fn choice(&self, label: &str) -> Option<ElementId> {
        self.control(label, |props| matches!(props, ElementProps::Choice(_)))
    }

    /// The option that the choice shows.
    pub fn selected_option(&self, choice: ElementId) -> &str {
        let tree = self.app.world.get_resource::<UiTree>().unwrap();
        match &tree.get(choice).unwrap().props {
            ElementProps::Choice(props) => &props.options[props.selected],
            props => panic!("{choice:?} is not a choice: {props:?}"),
        }
    }

    /// The control of this kind with this label in the visible layers.
    fn control(&self, label: &str, is_kind: fn(&ElementProps) -> bool) -> Option<ElementId> {
        let tree = self.app.world.get_resource::<UiTree>().unwrap();
        let has_label = |id: ElementId| self.label(id).as_deref() == Some(label);
        let mut open: Vec<ElementId> = tree
            .layers()
            .filter(|(_, layer)| layer.visible)
            .map(|(id, _)| id)
            .collect();
        while let Some(id) = open.pop() {
            if is_kind(&tree.get(id).unwrap().props) && has_label(id) {
                return Some(id);
            }
            open.extend(tree.children(id));
        }
        None
    }

    /// The text of the label of a control, such as a button or a slider.
    fn label(&self, control: ElementId) -> Option<String> {
        let tree = self.app.world.get_resource::<UiTree>().unwrap();
        tree.children(control)
            .iter()
            .find_map(|&child| match &tree.get(child).unwrap().props {
                ElementProps::Text(text) => Some(text.content.clone()),
                _ => None,
            })
    }

    /// The rectangle of an element in the last layout, in physical pixels.
    pub fn rect(&self, id: ElementId) -> UiRect {
        self.layout()
            .rect(id)
            .unwrap_or_else(|| panic!("element {id:?} has no layout"))
    }

    pub fn layout(&self) -> &UiLayout {
        self.app.world.get_resource::<UiLayout>().unwrap()
    }

    pub fn walk(&mut self, x: f32, z: f32) {
        self.controls.axes.insert("move_x".to_owned(), x);
        self.controls.axes.insert("move_forward".to_owned(), -z);
    }

    pub fn hold(&mut self, action: &str, held: bool) {
        self.controls.actions.insert(action.to_owned(), held);
    }

    pub fn entity(&self, name: &str) -> Entity {
        project::entity(&self.app.world, name)
    }

    /// The pose in the picture, which physics blends between the last two fixed steps.
    pub fn drawn(&self, entity: Entity) -> Affine3A {
        self.app
            .world
            .get_component::<GlobalTransform3D>(entity)
            .unwrap()
            .0
    }

    pub fn position(&self, name: &str) -> Vec3 {
        project::position(&self.app.world, name)
    }

    /// Walks in a straight line until the warden is this close to the target.
    pub fn walk_to(&mut self, target: &str, distance: f32) {
        self.walk_to_point(self.position(target), distance);
    }

    pub fn walk_to_point(&mut self, goal: Vec3, distance: f32) {
        for _ in 0..600 {
            let mut offset = goal - self.position("Warden");
            offset.y = 0.0;
            if offset.length() <= distance {
                self.walk(0.0, 0.0);
                self.run(0.5);
                return;
            }
            let direction = offset.normalize();
            self.walk(direction.x, direction.z);
            self.run(FRAME);
        }
        panic!("the warden did not reach {goal} in 10 seconds");
    }

    /// The texts, bars and icons of all the visible layers.
    pub fn screen(&self) -> Screen {
        Screen::read(&self.app, None)
    }

    /// The first bar on the screen shows the lantern oil, from 0 to 1.
    pub fn oil(&self) -> f32 {
        *self
            .screen()
            .bars
            .first()
            .expect("the screen shows the oil")
    }

    /// The prompt at the bottom of the screen, such as the prompt to light a lamp.
    pub fn prompt(&self) -> Screen {
        Screen::read(&self.app, Some(Anchor::Bottom))
    }

    /// The help in the top-right corner, which names the controls.
    pub fn control_help(&self) -> Screen {
        Screen::read(&self.app, Some(Anchor::TopRight))
    }

    /// The status message in the center of the screen, such as the result of a night.
    pub fn message(&self) -> String {
        Screen::read(&self.app, Some(Anchor::Center))
            .texts
            .join(" ")
    }

    /// True while the player plays this night, with no message on the screen.
    pub fn is_playing_night(&self, night: usize) -> bool {
        self.message().is_empty() && self.screen().shows(&format!("Night {night} of 3"))
    }

    pub fn glooms(&self) -> Vec<Vec3> {
        self.app
            .world
            .query::<Tag>()
            .into_iter()
            .filter(|(_, tag)| tag.0 == "gloom")
            .map(|(entity, _)| {
                self.app
                    .world
                    .get_component::<Transform3D>(entity)
                    .unwrap()
                    .position
            })
            .collect()
    }

    pub fn nearest_gloom_to(&self, name: &str) -> f32 {
        let center = self.position(name);
        self.glooms()
            .into_iter()
            .map(|gloom| Vec2::new(gloom.x - center.x, gloom.z - center.z).length())
            .fold(f32::INFINITY, f32::min)
    }

    /// Plays one frame in the way that a careful player would.
    /// It refills the lantern early, lights the nearest dark lamp and sprints away from Glooms.
    /// On a menu, such as the dawn, it presses the first button.
    pub fn play_a_frame(&mut self, is_refilling: &mut bool) {
        if self
            .app
            .world
            .get_resource::<UiTree>()
            .unwrap()
            .has_visible_modal()
        {
            self.press_first_button();
            return;
        }
        let warden = self.position("Warden");
        let ground_distance = |target: Vec3| Vec2::new(target.x - warden.x, target.z - warden.z);

        if self.oil() < 0.45 {
            *is_refilling = true;
        } else if self.oil() > 0.98 {
            *is_refilling = false;
        }

        // A lamp is nearer only by more than the tie distance, so a tiny change of the place
        // of the warden cannot select another lamp.
        let lamp = LAMPS
            .into_iter()
            .filter(|lamp| self.brightness(lamp) == 0.0)
            .map(|lamp| (lamp, ground_distance(self.position(lamp)).length()))
            .reduce(|nearest, next| {
                if next.1 < nearest.1 - TIE_DISTANCE {
                    next
                } else {
                    nearest
                }
            })
            .map(|(lamp, _)| lamp);
        let (goal, stop_distance) = match lamp {
            Some(lamp) if !*is_refilling => (self.position(lamp), 1.5),
            _ => (self.position("Hearth"), 2.2),
        };

        let offset = ground_distance(goal);
        let has_arrived = offset.length() <= stop_distance;
        let direction = if has_arrived {
            Vec2::ZERO
        } else {
            around_hearth(offset.normalize(), ground_distance(self.position("Hearth")))
        };
        let gloom_is_near = self.nearest_gloom_to("Warden") < 3.0;
        self.walk(direction.x, direction.y);
        self.hold("light", has_arrived && !*is_refilling);
        self.hold("sprint", gloom_is_near && !has_arrived);
        self.run(FRAME);
    }

    /// Presses the accept action on one frame and releases it on the next, through the
    /// recorded input. A menu gives the focus to its first button, such as Next night.
    pub fn press_first_button(&mut self) {
        self.walk(0.0, 0.0);
        self.hold("light", false);
        self.hold("sprint", false);
        if self.controls.actions.remove(ACCEPT).is_none() {
            self.hold(ACCEPT, true);
        }
        self.run(FRAME);
    }

    /// Lets the Glooms hunt the warden, and returns the fastest speed of a Gloom in units each
    /// second.
    pub fn fastest_hunting_gloom(&mut self, seconds: f32) -> f32 {
        self.walk_to("Lamp2", 3.0);
        let mut fastest: f32 = 0.0;
        for _ in 0..(seconds / FRAME).round() as u32 {
            let before = self.glooms();
            self.run(FRAME);
            for (old, new) in before.iter().zip(self.glooms()) {
                let moved = Vec2::new(new.x - old.x, new.z - old.z).length();
                fastest = fastest.max(moved / FRAME);
            }
        }
        fastest
    }

    /// Walks to the lamp and holds the light action until the lamp burns.
    pub fn light(&mut self, lamp: &str) {
        self.light_or_wait_at(lamp, true);
    }

    /// Walks to the lamp and stays there for the time that lights it, with the light action held
    /// or not.
    pub fn light_or_wait_at(&mut self, lamp: &str, held: bool) {
        self.walk_to(lamp, 1.4);
        self.hold("light", held);
        self.run(1.5);
        self.hold("light", false);
    }

    /// Lights each lamp, and goes back to the hearth after each one until the end of the night.
    pub fn light_every_lamp(&mut self) {
        for lamp in LAMPS {
            self.light(lamp);
            if !self.message().is_empty() {
                return;
            }
            self.walk_to("Hearth", 2.0);
            self.run(2.0);
        }
    }

    /// Lights the lamp and returns how much of its light it loses each second.
    pub fn dimming_of_a_new_flame(&mut self, lamp: &str) -> f32 {
        self.light(lamp);
        let start = self.brightness(lamp);
        self.run(3.0);
        (start - self.brightness(lamp)) / 3.0
    }

    /// Presses Play again on the result of a loss or a win.
    pub fn start_again(&mut self) {
        self.continue_with("Play again", Device::Keyboard);
    }

    /// Presses Next night on the dawn screen.
    pub fn next_night(&mut self) {
        self.continue_with("Next night", Device::Keyboard);
    }

    /// Stops, and presses the button of a result screen. The night starts in the next fixed update.
    pub fn continue_with(&mut self, button: &str, device: Device) {
        self.walk(0.0, 0.0);
        self.hold("light", false);
        self.hold("sprint", false);
        self.press(button, device);
        self.run(FRAME);
    }

    pub fn pause_reason(&self) -> Option<PauseReason> {
        self.app.world.get_resource::<Time>().unwrap().paused
    }

    /// The text scale that the player selected.
    pub fn text_scale(&self) -> f32 {
        self.app
            .world
            .get_resource::<UiViewport>()
            .unwrap()
            .text_scale
    }

    pub fn brightness(&self, name: &str) -> f32 {
        self.app
            .world
            .get_component::<PointLight>(self.entity(name))
            .unwrap()
            .intensity
    }

    /// The effect file of the particles of the entity, and its live particles.
    pub fn particles(&self, name: &str) -> (Option<String>, u32) {
        let entity = self.entity(name);
        let server = self.app.world.get_resource::<AssetServer>().unwrap();
        let effect = self
            .app
            .world
            .get_component::<Particles>(entity)
            .and_then(|particles| server.path(particles.effect))
            .map(ToString::to_string);
        let count = self
            .app
            .world
            .get_component::<ParticlesState>(entity)
            .map_or(0, |state| {
                state.emitters.iter().map(|emitter| emitter.count).sum()
            });
        (effect, count)
    }
}

/// Turns to one side when the hearth is directly in front of the warden.
fn around_hearth(direction: Vec2, to_hearth: Vec2) -> Vec2 {
    let is_in_front = direction.dot(to_hearth.normalize()) > 0.5;
    if to_hearth.length() > 1.9 || !is_in_front {
        return direction;
    }
    let side = to_hearth.perp().normalize();
    // On the line through the hearth both sides are equal, so the warden takes a fixed side.
    let miss_distance = to_hearth.length() * side.dot(direction);
    if miss_distance < -TIE_DISTANCE {
        -side
    } else {
        side
    }
}
