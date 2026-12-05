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
        // Bevy caches specialized pipelines by their variant key. See THIRD_PARTY.md.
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

    #[cfg(test)]
    pub(crate) fn pipelines_made_during_play(&self) -> u64 {
        self.pipelines_made_during_play
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_new_pipelines_after_warmup_increase_the_count() {
        let adapter =
            crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
        let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Standard))
            .expect("Standard capabilities");
        let (device, _) = pollster::block_on(adapter.request_device(
            &crate::gpu::device_descriptor("pipeline_catalog_test", &caps),
        ))
        .expect("headless GPU device");
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(
                "@vertex fn vs() -> @builtin(position) vec4f { return vec4f(0.0); }
                 @fragment fn fs() -> @location(0) vec4f { return vec4f(1.0); }"
                    .into(),
            ),
        });
        let descriptor = wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        };
        let mut catalog = PipelineCatalog::new(RenderLevel::Standard, format);
        let warm = catalog.render_pipeline(PipelinePass::Grid, &device, &descriptor);
        catalog.finish_warmup();

        let reused = catalog.render_pipeline(PipelinePass::Grid, &device, &descriptor);
        assert_eq!(warm, reused, "the catalog reuses a warm pipeline");
        assert_eq!(catalog.pipelines_made_during_play(), 0);

        let new = catalog.render_pipeline(PipelinePass::Sprite, &device, &descriptor);
        assert_ne!(new, warm, "a different pass needs its own pipeline");
        assert_eq!(catalog.pipelines_made_during_play(), 1);
        let reused = catalog.render_pipeline(PipelinePass::Sprite, &device, &descriptor);
        assert_eq!(reused, new);
        assert_eq!(catalog.pipelines_made_during_play(), 1);
    }
}
