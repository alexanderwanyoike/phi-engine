use phi_core::{App, Plugin};

use crate::{UiDrawList, UiLayout, UiTree, UiViewport};

/// Adds the interface tree, its layout and its draw list to an app.
/// The window host keeps `UiViewport` up to date.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn name(&self) -> &'static str {
        "phi_ui"
    }

    fn build(&self, app: &mut App) {
        app.insert_resource(UiTree::new())
            .insert_resource(UiViewport::default())
            .insert_resource(UiLayout::default())
            .insert_resource(UiDrawList::default());
    }
}
