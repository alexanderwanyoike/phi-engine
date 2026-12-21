use std::time::Duration;

use kira::sound::static_sound::StaticSoundData;
use phi_asset::{AssetError, AssetKind, AssetLoader, DependencyBytes, LoadContext};

use crate::decode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundFormat {
    Wav,
    Ogg,
}

/// The loader decodes the whole file. A playing sound shares the frames, so a reload does not change it.
#[derive(Debug)]
pub struct Sound {
    format: SoundFormat,
    data: StaticSoundData,
}

impl Sound {
    pub fn duration(&self) -> Duration {
        self.data.duration()
    }

    pub fn format(&self) -> SoundFormat {
        self.format
    }

    pub(crate) fn data(&self) -> &StaticSoundData {
        &self.data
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
            (SoundFormat::Wav, decode::wav(bytes).map_err(error)?)
        } else {
            (SoundFormat::Ogg, decode::ogg(bytes).map_err(error)?)
        };
        context.set_asset(Sound { format, data });
        Ok(())
    }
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

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn an_ogg_on_the_desktop_keeps_its_file_bytes_and_the_length_of_its_last_page() {
        let file = include_bytes!("../tests/fixtures/tone.ogg");
        let sound = load("assets/sounds/tone.ogg", file.to_vec());
        assert!(matches!(&sound.data, SoundData::Stream { bytes, .. } if bytes[..] == file[..]));
        assert_eq!(sound.duration(), Duration::from_secs_f64(1103.0 / 22050.0));
    }
}
