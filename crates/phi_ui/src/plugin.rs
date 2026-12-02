use phi_core::{App, Plugin, Stage, World};

use crate::{UiDrawList, UiFonts, UiLayout, UiStatus, UiTree, UiViewport};

/// Adds the interface tree, its layout and its draw list to an app.
/// The window host keeps `UiViewport` up to date. An app that has no `UiFonts`
/// before it adds the plugin gets the bundled fonts.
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
            .insert_resource(UiStatus::default())
            .add_system(Stage::PostUpdate, update_layout);
    }
}

/// Runs after the scripts changed the tree in `Update`, so the renderer gets the layout of this frame.
fn update_layout(world: &mut World) {
    let Some(mut fonts) = world.remove_resource::<UiFonts>() else {
        return;
    };
    if let Some(mut layout) = world.remove_resource::<UiLayout>() {
        let draw_list = match (
            world.get_resource::<UiTree>(),
            world.get_resource::<UiViewport>(),
        ) {
            (Some(tree), Some(viewport)) if layout.update(tree, viewport, &mut fonts) => {
                Some(UiDrawList::build(tree, &layout))
            }
            _ => None,
        };
        if let Some(draw_list) = draw_list {
            world.insert_resource(draw_list);
        }
        world.insert_resource(layout);
    }
    world.insert_resource(fonts);
}
