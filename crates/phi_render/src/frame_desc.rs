use phi_scene::{Environment, PostProcessSettings};

use crate::{
    Camera2DDesc, Camera3DDesc, GraphicsSettings, MeshInstanceDesc, PointLightDesc, SpriteDesc,
    SunDesc, UiFrameDesc,
};

/// Everything that the renderer needs to draw one frame. The extract step makes it from the
/// world in `PostUpdate`, and the renderer reads only this. It has no GPU types, so that tests
/// and tools can read what a frame shows.
#[derive(Debug, Clone)]
pub struct FrameDesc {
    pub camera_2d: Camera2DDesc,
    pub camera_3d: Camera3DDesc,
    pub environment: Environment,
    pub sun: SunDesc,
    /// The point lights that have a position, in the order of the world.
    pub point_lights: Vec<PointLightDesc>,
    /// The visible meshes that have a position, in the order of the world.
    pub meshes: Vec<MeshInstanceDesc>,
    /// The visible sprites, from the lowest `z` to the highest, then by entity ID.
    /// The renderer draws them in this order.
    pub sprites: Vec<SpriteDesc>,
    pub ui: UiFrameDesc,
    pub post: PostProcessSettings,
    pub graphics: GraphicsSettings,
    /// The game time in seconds.
    pub time: f32,
}
