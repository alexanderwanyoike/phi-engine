use phi_core::World;

use crate::FrameDesc;

impl FrameDesc {
    /// Reads what the frame shows from the world. A world with no camera, no sun or no
    /// post-process settings gets the default of the scene for each.
    pub fn extract(_world: &World) -> Self {
        todo!("the extract step")
    }
}
