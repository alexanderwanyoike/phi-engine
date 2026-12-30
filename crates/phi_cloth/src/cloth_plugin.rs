use phi_core::{App, Plugin, Stage};
use phi_scene::ClothEnabled;

use crate::change_cloth::change_cloth;
use crate::follow_cloth::follow_cloth;
use crate::follow_new_rig::follow_new_rig;
use crate::pins::pin_cloth;
use crate::start_new_cloth::start_new_cloth;

/// The project loader adds it after `RagdollPlugin`, so that its systems in `FixedUpdate` see the
/// clip pose and the ragdoll targets of the same step, and its bones pass in `FixedPostUpdate`
/// comes after the physics step (ADR 0026).
pub struct ClothPlugin;

impl Plugin for ClothPlugin {
    fn name(&self) -> &'static str {
        "phi_cloth"
    }

    fn build(&self, app: &mut App) {
        app.insert_resource(ClothEnabled)
            .add_system(Stage::FixedUpdate, follow_new_rig)
            .add_system(Stage::FixedUpdate, pin_cloth)
            .add_system(Stage::FixedUpdate, change_cloth)
            .add_system(Stage::FixedUpdate, start_new_cloth)
            .add_system(Stage::FixedPostUpdate, follow_new_rig)
            .add_system(Stage::FixedPostUpdate, follow_cloth);
    }
}
