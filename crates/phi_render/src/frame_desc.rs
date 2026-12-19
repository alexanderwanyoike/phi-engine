use std::{collections::HashMap, sync::Arc};

use phi_core::{Entity, Mat4};
use phi_scene::{DebugLines, Environment, MaterialParams, PostProcessSettings, TextureLink};

use crate::{
    Camera2DDesc, Camera3DDesc, GraphicsSettings, LocalLightDesc, MeshInstanceDesc, ParticleFrame,
    PointLightDesc, RenderAssets, RenderTextureDesc, SpotLightDesc, SpriteDesc, SunDesc,
    UiFrameDesc, ViewDesc,
};

/// Everything that the renderer needs to draw one frame. The extract step makes it from the
/// world in `PostUpdate`, and the renderer reads only this. It has no GPU types, so that tests
/// and tools can read what a frame shows.
#[derive(Debug, Clone)]
pub struct FrameDesc {
    pub assets: Arc<RenderAssets>,
    pub camera_2d: Camera2DDesc,
    pub camera_3d: Camera3DDesc,
    /// Active texture views in draw order.
    pub views: Vec<ViewDesc>,
    pub skipped_views: Vec<crate::SkippedView>,
    pub render_textures: Vec<RenderTextureDesc>,
    /// Names of texture cameras and entities that sample render textures, for draw errors.
    pub texture_entity_names: HashMap<Entity, String>,
    pub environment: Environment,
    pub screen_effects: Vec<phi_asset::Handle<phi_scene::GameMaterial>>,
    /// The sky material and its params. The renderers draw the built-in gradient.
    pub sky: phi_scene::Sky,
    pub sun: SunDesc,
    /// The point lights that have a position, in the order of the world.
    pub point_lights: Vec<PointLightDesc>,
    pub spot_lights: Vec<SpotLightDesc>,
    /// The visible meshes that have a position, in the order of the world.
    pub meshes: Vec<MeshInstanceDesc>,
    /// The parameter overrides of visible meshes, by entity.
    pub material_params: HashMap<Entity, Arc<MaterialParams<TextureLink>>>,
    /// World-space joint matrices of the visible skins.
    pub joint_matrices: Vec<Mat4>,
    /// The visible sprites, from the lowest `z` to the highest, then by entity ID.
    /// The renderer draws them in this order.
    pub sprites: Vec<SpriteDesc>,
    pub particles: ParticleFrame,
    pub ui: UiFrameDesc,
    /// Debug geometry that the renderer draws over the scene.
    pub debug_lines: DebugLines,
    pub post: PostProcessSettings,
    pub graphics: GraphicsSettings,
    /// The game time in seconds.
    pub time: f32,
}

impl FrameDesc {
    /// Point lights followed by spot lights, in the order used by the mesh light lists.
    pub fn local_lights(&self) -> impl Iterator<Item = LocalLightDesc> + '_ {
        self.point_lights
            .iter()
            .copied()
            .map(LocalLightDesc::from)
            .chain(self.spot_lights.iter().copied().map(LocalLightDesc::from))
    }

    /// Returns a light by its index in the combined light list.
    pub fn local_light(&self, index: usize) -> Option<LocalLightDesc> {
        if index < self.point_lights.len() {
            self.point_lights
                .get(index)
                .copied()
                .map(LocalLightDesc::from)
        } else {
            self.spot_lights
                .get(index - self.point_lights.len())
                .copied()
                .map(LocalLightDesc::from)
        }
    }
}
