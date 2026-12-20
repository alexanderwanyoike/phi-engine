use phi_render::{FrameDesc, MaterialStates, RenderLevel};

use super::sky_pipelines::SkyPipelines;
use super::SkyTargets;
use crate::{frame_textures::FrameTextures, sky_light::GameSkyLight};

/// The game sky of a build with no shader composer. It has no pipelines, so each view draws
/// the gradient, and it gives no material state.
pub(super) struct NoGameSky;

impl NoGameSky {
    pub(super) fn new(
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        _layouts: (wgpu::BindGroupLayout, Option<wgpu::BindGroupLayout>),
        _targets: &SkyTargets,
        _level: RenderLevel,
    ) -> Self {
        Self
    }

    pub(super) fn prepare(
        &mut self,
        _device: &wgpu::Device,
        _queue: &wgpu::Queue,
        _frame: &FrameDesc,
        _textures: &mut FrameTextures<'_>,
    ) {
    }

    pub(super) fn ready(&self) -> Option<(&SkyPipelines, Option<&wgpu::BindGroup>)> {
        None
    }

    pub(super) fn light(&self) -> Option<GameSkyLight<'_>> {
        None
    }

    pub(super) fn states(&self, base: MaterialStates) -> MaterialStates {
        base
    }
}
