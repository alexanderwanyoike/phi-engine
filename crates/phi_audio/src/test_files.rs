use std::io::Cursor;
use std::sync::Arc;
use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;

use crate::{AudioPlugin, Sound};

pub(crate) fn wav(sample: i16) -> Vec<u8> {
    wav_samples(1, &[sample; 16])
}

pub(crate) fn wav_samples(channels: u16, samples: &[i16]) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(
        &mut bytes,
        hound::WavSpec {
            channels,
            sample_rate: 8000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )
    .unwrap();
    for &sample in samples {
        writer.write_sample(sample).unwrap();
    }
    writer.finalize().unwrap();
    bytes.into_inner()
}

pub(crate) fn load(path: &str, bytes: Vec<u8>) -> Arc<Sound> {
    let reader = MemoryReader::default();
    reader.insert(path, bytes).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AudioPlugin { headless: true });
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<Sound>(path).unwrap();
    server
        .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
        .unwrap();
    server.assets::<Sound>().get(handle).unwrap().clone()
}
