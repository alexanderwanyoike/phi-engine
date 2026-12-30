use std::sync::Arc;
use std::time::Duration;

use kira::sound::static_sound::StaticSoundData;
use phi_asset::{AssetError, AssetKind, AssetLoader, DependencyBytes, LoadContext};

use crate::decode;
use crate::ogg_decoder::OggDecoder;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundFormat {
    Wav,
    Ogg,
}

/// A playing sound shares the frames or the bytes, so a reload does not change it.
#[derive(Debug)]
pub struct Sound {
    format: SoundFormat,
    data: SoundData,
}

#[derive(Debug)]
pub(crate) enum SoundData {
    /// The frames that the loader decodes: a WAV, and a short Ogg.
    Static(Box<StaticSoundData>),
    /// A long Ogg, which decodes while it plays. On the desktop, kira decodes it on its own
    /// thread. In the browser, the mixer decodes the next packet in its render call.
    Stream {
        bytes: Arc<[u8]>,
        frames: usize,
        sample_rate: u32,
    },
}

impl SoundData {
    fn seconds(&self) -> f64 {
        match self {
            Self::Static(data) => data.duration().as_secs_f64(),
            Self::Stream {
                frames,
                sample_rate,
                ..
            } => *frames as f64 / f64::from(*sample_rate),
        }
    }
}

impl Sound {
    pub fn duration(&self) -> Duration {
        Duration::from_secs_f64(self.data.seconds())
    }

    pub fn format(&self) -> SoundFormat {
        self.format
    }

    pub(crate) fn data(&self) -> &SoundData {
        &self.data
    }

    /// An Ogg that streams from its bytes, whatever its length.
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn ogg_stream(bytes: &[u8]) -> Self {
        Self {
            format: SoundFormat::Ogg,
            data: stream(Arc::from(bytes)).unwrap(),
        }
    }
}

pub(crate) struct SoundLoader;

impl AssetLoader for SoundLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["wav", "ogg"]
    }

    fn load(
        &self,
        bytes: &[u8],
        _: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        let error = |cause| AssetError::Parse {
            path: context.path().to_string(),
            kind: AssetKind::Sound,
            cause,
        };
        let (format, data) = if context.path().extension().eq_ignore_ascii_case("wav") {
            let data = decode::wav(bytes).map_err(error)?;
            (SoundFormat::Wav, SoundData::Static(Box::new(data)))
        } else {
            (SoundFormat::Ogg, ogg_data(bytes).map_err(error)?)
        };
        context.set_asset(Sound { format, data });
        Ok(())
    }
}

/// Only long files stream (music), and short effects (steps, shots) play from decoded frames, as
/// in Godot and Unity. On the desktop, kira starts one decode thread for each streamed sound, and
/// a stream is silent until that thread has frames. In the browser, each play of a stream decodes
/// again in the audio callback.
const STREAM_SECONDS: f64 = 10.0;

fn ogg_data(bytes: &[u8]) -> Result<SoundData, String> {
    let data = stream(Arc::from(bytes))?;
    if data.seconds() > STREAM_SECONDS {
        Ok(data)
    } else {
        decode::ogg(bytes).map(|data| SoundData::Static(Box::new(data)))
    }
}

/// The header and the last page are read now, so a bad file is still a load error.
pub(crate) fn stream(bytes: Arc<[u8]>) -> Result<SoundData, String> {
    let decoder = OggDecoder::new(Arc::clone(&bytes)).map_err(|cause| cause.to_string())?;
    Ok(SoundData::Stream {
        frames: decoder.length(),
        sample_rate: decoder.sample_rate(),
        bytes,
    })
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::SoundData;
    use crate::test_files::{load, wav};

    #[test]
    fn a_mono_wav_decodes_into_the_same_left_and_right_frames() {
        let sound = load("assets/sounds/tone.wav", wav(4096));
        let SoundData::Static(data) = &sound.data else {
            panic!("a WAV is static");
        };
        assert_eq!(data.sample_rate, 8000);
        assert_eq!(data.frames.len(), 16);
        for frame in data.frames.iter() {
            assert_eq!((frame.left, frame.right), (0.125, 0.125));
        }
    }

    #[test]
    fn a_short_ogg_plays_from_its_decoded_frames() {
        let sound = load(
            "assets/sounds/tone.ogg",
            include_bytes!("../tests/fixtures/tone.ogg").to_vec(),
        );
        let SoundData::Static(data) = &sound.data else {
            panic!("a short Ogg is static");
        };
        assert_eq!(data.frames.len(), 1103);
    }

    #[test]
    fn a_long_ogg_keeps_its_file_bytes_and_the_length_of_its_last_page() {
        let file = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/web/fixtures/music/assets/sounds/cool-adventure.ogg"
        ))
        .unwrap();
        let sound = load("assets/sounds/cool-adventure.ogg", file.clone());
        assert!(matches!(&sound.data, SoundData::Stream { bytes, .. } if bytes[..] == file[..]));
        assert_eq!(
            sound.duration(),
            Duration::from_secs_f64(4_779_871.0 / 44_100.0)
        );
    }
}
