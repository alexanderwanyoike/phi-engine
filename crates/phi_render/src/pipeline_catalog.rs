use std::collections::HashMap;

use crate::RenderLevel;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub(crate) enum PipelinePass {
    Sky,
    Mesh,
    Grid,
    Sprite,
    BloomPrefilter,
    BloomDownsample,
    BloomUpsample,
    PostProcess,
    UiShapes,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct VariantKey {
    level: RenderLevel,
    output_format: wgpu::TextureFormat,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct PipelineKey {
    pass: PipelinePass,
    variant: VariantKey,
}

/// Holds the engine's GPU pipelines for a renderer and counts actual new pipelines during play.
pub(crate) struct PipelineCatalog {
    variant: VariantKey,
    pipelines: HashMap<PipelineKey, wgpu::RenderPipeline>,
    warm: bool,
    pipelines_made_during_play: u64,
}

impl PipelineCatalog {
    pub(crate) fn new(level: RenderLevel, output_format: wgpu::TextureFormat) -> Self {
        Self {
            variant: VariantKey {
                level,
                output_format,
            },
            pipelines: HashMap::new(),
            warm: false,
            pipelines_made_during_play: 0,
        }
    }

    pub(crate) fn render_pipeline(
        &mut self,
        pass: PipelinePass,
        device: &wgpu::Device,
        descriptor: &wgpu::RenderPipelineDescriptor<'_>,
    ) -> wgpu::RenderPipeline {
        let key = PipelineKey {
            pass,
            variant: self.variant,
        };
        if let Some(pipeline) = self.pipelines.get(&key) {
            return pipeline.clone();
        }

        let pipeline = device.create_render_pipeline(descriptor);
        self.pipelines.insert(key, pipeline.clone());
        if self.warm {
            self.pipelines_made_during_play += 1;
        }
        pipeline
    }

    pub(crate) fn finish_warmup(&mut self) {
        self.warm = true;
    }

    pub(crate) fn pipelines_made_during_play(&self) -> u64 {
        self.pipelines_made_during_play
    }
}
