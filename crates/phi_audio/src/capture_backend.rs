use kira::backend::{Backend, Renderer};
use kira::{AudioManager, AudioManagerSettings};

/// A kira backend that renders frames on request, so tests can read the mix.
pub(crate) struct CaptureBackend {
    renderer: Option<Renderer>,
}

impl Backend for CaptureBackend {
    type Settings = u32;
    type Error = ();

    fn setup(sample_rate: u32, _: usize) -> Result<(Self, u32), ()> {
        Ok((Self { renderer: None }, sample_rate))
    }

    fn start(&mut self, renderer: Renderer) -> Result<(), ()> {
        self.renderer = Some(renderer);
        Ok(())
    }
}

impl CaptureBackend {
    pub(crate) fn frames(&mut self, count: usize) -> Vec<(f32, f32)> {
        let renderer = self.renderer.as_mut().unwrap();
        renderer.on_start_processing();
        let mut samples = vec![0.0; count * 2];
        renderer.process(&mut samples, 2);
        samples.chunks(2).map(|pair| (pair[0], pair[1])).collect()
    }
}

pub(crate) fn capture(sample_rate: u32) -> AudioManager<CaptureBackend> {
    AudioManager::new(AudioManagerSettings {
        backend_settings: sample_rate,
        ..AudioManagerSettings::default()
    })
    .unwrap()
}
