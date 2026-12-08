use phi_core::{App, Plugin, Stage, Time, World};
use phi_input::{Cursor, InputState};

use crate::pause_action::toggle_pause;
use crate::{
    ElementId, FocusScope, UiAction, UiDrawList, UiEvents, UiFocus, UiFonts, UiLayout, UiTree,
    UiViewport,
};

/// Adds the interface tree, its layout, its draw list and its focus to an app.
/// The window host keeps `UiViewport` up to date. An app that has no `UiFonts`
/// before it adds the plugin gets the bundled fonts. Add it after the input plugin, so that
/// its focus reads the input of each frame after the input plugin reads the devices.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn name(&self) -> &'static str {
        "phi_ui"
    }

    fn build(&self, app: &mut App) {
        app.world.resource_or_default::<UiFonts>();
        app.insert_resource(UiTree::new())
            .insert_resource(UiViewport::default())
            .insert_resource(UiLayout::default())
            .insert_resource(UiDrawList::default())
            .insert_resource(UiFocus::default())
            .insert_resource(UiEvents::default())
            .add_system(Stage::Startup, bind_ui_actions)
            .add_system(Stage::PreUpdate, update_focus)
            .add_system(Stage::PreUpdate, toggle_pause)
            .add_system(Stage::PostUpdate, {
                let mut drawn = None;
                move |world| update_layout(world, &mut drawn)
            });
    }
}

/// Runs at the start, after all plugins added their resources.
fn bind_ui_actions(world: &mut World) {
    if let Some(input) = world.get_resource_mut::<InputState>() {
        UiAction::bind_missing(&mut input.map);
    }
}

/// Runs after the input plugin reads the input of the frame, so that the scripts get the
/// events of this frame in `Update`. It uses the layout of the last frame, which is the
/// picture that the player sees.
fn update_focus(world: &mut World) {
    let Some(mut focus) = world.remove_resource::<UiFocus>() else {
        return;
    };
    // The frame time, which also passes while the game is paused.
    let dt = world.get_resource::<Time>().map_or(0.0, |time| time.delta);
    let scope = match (
        world.get_resource::<UiTree>(),
        world.get_resource::<UiLayout>(),
    ) {
        (Some(tree), Some(layout)) => Some(FocusScope::new(tree, layout)),
        _ => None,
    };
    if let Some(cursor) = world.get_resource_mut::<Cursor>() {
        cursor.set_menu_open(scope.as_ref().is_some_and(FocusScope::is_modal));
    }
    let viewport = world
        .get_resource::<UiViewport>()
        .copied()
        .unwrap_or_default();
    let events = match (scope, world.get_resource_mut::<InputState>()) {
        (Some(scope), Some(input)) => focus.update(input, &scope, &viewport, dt),
        _ => Vec::new(),
    };
    world.resource_or_default::<UiEvents>().set(events);
    world.insert_resource(focus);
}

/// Runs after the scripts changed the tree in `Update`, so the renderer gets the layout of this frame.
/// It makes the draw list again when the layout, the tree or the focus changed. `drawn` holds the
/// tree revision and the focus of the last draw list.
fn update_layout(world: &mut World, drawn: &mut Option<(u64, Option<ElementId>)>) {
    let focus = world.get_resource::<UiFocus>().and_then(UiFocus::focused);
    let Some(mut fonts) = world.remove_resource::<UiFonts>() else {
        return;
    };
    if let Some(mut layout) = world.remove_resource::<UiLayout>() {
        let rebuilt = match (
            world.get_resource::<UiTree>(),
            world.get_resource::<UiViewport>(),
        ) {
            (Some(tree), Some(viewport)) => {
                let laid_out = layout.update(tree, viewport, &mut fonts);
                let inputs = Some((tree.revision(), focus));
                (laid_out || inputs != *drawn)
                    .then(|| (inputs, UiDrawList::build(tree, &layout, focus)))
            }
            _ => None,
        };
        if let Some((inputs, draw_list)) = rebuilt {
            *drawn = inputs;
            world.insert_resource(draw_list);
        }
        world.insert_resource(layout);
    }
    world.insert_resource(fonts);
}
