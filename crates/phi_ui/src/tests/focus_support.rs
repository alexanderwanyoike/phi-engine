use std::collections::{HashMap, HashSet};

use phi_core::{App, Stage, Vec2};
use phi_input::{GamepadAxis, GamepadButton, InputBinding, InputMap, InputState, KeyCode};

use super::support::{bar, button, child, layer};
use crate::{
    ContainerProps, Element, ElementId, ElementProps, LayerProps, UiEvent, UiEvents, UiFocus,
    UiLayout, UiPlugin, UiTree,
};

pub const FRAME: f32 = 1.0 / 60.0;

/// An app with the interface and an input without the gamepad backend, so that a test sets
/// the gamepad state. It inserts the elements with IDs from 1 and lays them out.
pub fn app_with(elements: Vec<Element>) -> App {
    let mut map = InputMap::default();
    map.bind_action("light", vec![InputBinding::Key(KeyCode::Space)]);
    app_with_map(map, elements)
}

/// An app as `app_with` makes it, with the actions and axes of a game.
pub fn app_with_map(map: InputMap, elements: Vec<Element>) -> App {
    let mut app = App::new();
    app.insert_resource(InputState::with_map(map))
        .add_system(Stage::PreUpdate, |world| {
            if let Some(input) = world.get_resource_mut::<InputState>() {
                input.evaluate_frame();
            }
        })
        .add_plugin(UiPlugin)
        .add_system(Stage::PostUpdate, |world| {
            if let Some(input) = world.get_resource_mut::<InputState>() {
                input.end_frame();
            }
        });
    let tree = app.world.get_resource_mut::<UiTree>().unwrap();
    for (index, element) in elements.into_iter().enumerate() {
        tree.insert(ElementId(index as u32 + 1), element)
            .expect("the test tree is valid");
    }
    app.tick(FRAME);
    app
}

/// A layer with a column of buttons, each with a bar as its label. The layer has ID 1, the
/// column ID 2, and the buttons IDs 3, 5, 7 and so on.
pub fn menu(modal: bool, buttons: usize) -> Vec<Element> {
    let mut elements = vec![
        layer(LayerProps {
            modal,
            ..LayerProps::default()
        }),
        child(
            1,
            ElementProps::Column(ContainerProps {
                gap: 12.0,
                ..ContainerProps::default()
            }),
        ),
    ];
    for index in 0..buttons {
        let id = 3 + 2 * index as u32;
        elements.push(child(2, button(false)));
        elements.push(child(id, bar(200.0, 20.0)));
    }
    elements
}

pub fn input(app: &mut App) -> &mut InputState {
    app.world.get_resource_mut::<InputState>().unwrap()
}

pub fn focused(app: &App) -> Option<u32> {
    let focus = app.world.get_resource::<UiFocus>().unwrap();
    focus.focused().map(|id| id.0)
}

/// The events of the last frame.
pub fn events(app: &App) -> Vec<UiEvent> {
    app.world
        .get_resource::<UiEvents>()
        .unwrap()
        .events()
        .to_vec()
}

/// Holds a key for one frame, and releases it in the next frame.
pub fn tap_key(app: &mut App, key: KeyCode) {
    input(app).set_key(key, true);
    app.tick(FRAME);
    input(app).set_key(key, false);
    app.tick(FRAME);
}

/// Holds a gamepad button for one frame, and releases it in the next frame.
pub fn tap_button(app: &mut App, button: GamepadButton) {
    set_pad(app, &[button], &[]);
    app.tick(FRAME);
    set_pad(app, &[], &[]);
    app.tick(FRAME);
}

/// Pushes the left stick for one frame, and lets it go in the next frame.
pub fn tap_stick(app: &mut App, axis: GamepadAxis, value: f32) {
    set_pad(app, &[], &[(axis, value)]);
    app.tick(FRAME);
    set_pad(app, &[], &[]);
    app.tick(FRAME);
}

pub fn set_pad(app: &mut App, buttons: &[GamepadButton], axes: &[(GamepadAxis, f32)]) {
    let buttons: HashSet<GamepadButton> = buttons.iter().copied().collect();
    let axes: HashMap<GamepadAxis, f32> = axes.iter().copied().collect();
    input(app).set_gamepad_state(buttons, axes);
}

/// The centre of an element in normalized device coordinates, where the host puts the mouse.
pub fn centre_of(app: &App, id: u32) -> Vec2 {
    let layout = app.world.get_resource::<UiLayout>().unwrap();
    let rect = layout
        .rect(ElementId(id))
        .expect("the element has a layout");
    let viewport = app.world.get_resource::<crate::UiViewport>().unwrap();
    let x = rect.x + rect.width / 2.0;
    let y = rect.y + rect.height / 2.0;
    Vec2::new(
        x / viewport.width as f32 * 2.0 - 1.0,
        1.0 - y / viewport.height as f32 * 2.0,
    )
}

/// A point in physical pixels in normalized device coordinates, where the host puts the mouse.
pub fn ndc_of(app: &App, x: f32, y: f32) -> Vec2 {
    let viewport = app.world.get_resource::<crate::UiViewport>().unwrap();
    Vec2::new(
        x / viewport.width as f32 * 2.0 - 1.0,
        1.0 - y / viewport.height as f32 * 2.0,
    )
}

/// The value part of a control in the layout of the last frame.
pub fn part_of(app: &App, id: u32) -> crate::UiRect {
    let layout = app.world.get_resource::<UiLayout>().unwrap();
    layout
        .part(ElementId(id))
        .unwrap_or_else(|| panic!("control {id} has a value part"))
}

/// Holds a key for one frame, and gives the events of that frame.
pub fn events_of_key(app: &mut App, key: KeyCode) -> Vec<UiEvent> {
    input(app).set_key(key, true);
    app.tick(FRAME);
    let events = events(app);
    input(app).set_key(key, false);
    app.tick(FRAME);
    events
}
