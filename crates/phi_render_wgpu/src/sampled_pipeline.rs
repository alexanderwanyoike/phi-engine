use phi_render::Msaa;

pub(crate) struct SampledPipeline {
    single: wgpu::RenderPipeline,
    four: Option<wgpu::RenderPipeline>,
}

impl SampledPipeline {
    pub(crate) fn new(
        device: &wgpu::Device,
        mut descriptor: wgpu::RenderPipelineDescriptor<'_>,
        msaa4_available: bool,
    ) -> Self {
        let single = device.create_render_pipeline(&descriptor);
        let four = msaa4_available.then(|| {
            descriptor.multisample.count = u32::from(Msaa::X4);
            device.create_render_pipeline(&descriptor)
        });
        Self { single, four }
    }

    pub(crate) fn for_samples(&self, samples: Msaa) -> &wgpu::RenderPipeline {
        match samples {
            Msaa::Off => &self.single,
            Msaa::X4 => self.four.as_ref().expect("four-sample pipeline"),
        }
    }
}
