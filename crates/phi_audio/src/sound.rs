use std::sync::Arc;

use kira::sound::static_sound::StaticSoundData;
use phi_asset::{AssetError, AssetKind, AssetLoader, DependencyBytes, LoadContext};

use crate::decode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundFormat {
    Wav,
    Ogg,
}

/// Encoded source bytes stay available for streaming and repeated playback.
#[derive(Debug)]
pub struct Sound {
    bytes: Arc<[u8]>,
    format: SoundFormat,
    data: StaticSoundData,
}

impl Sound {
    pub fn bytes(&self) -> &Arc<[u8]> {
        &self.bytes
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
        context.set_asset(Sound {
            bytes: Arc::from(bytes),
            format,
            data,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::test_files::{load, wav};

    #[test]
    fn a_mono_wav_decodes_into_the_same_left_and_right_frames() {
        let sound = load("assets/sounds/tone.wav", wav(4096));
        assert_eq!(sound.data.sample_rate, 8000);
        assert_eq!(sound.data.frames.len(), 16);
        for frame in sound.data.frames.iter() {
            assert_eq!((frame.left, frame.right), (0.125, 0.125));
        }
    }
}
