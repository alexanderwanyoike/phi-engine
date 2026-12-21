use std::io::Cursor;
use std::sync::Arc;

use phi_asset::{AssetError, AssetKind, AssetLoader, DependencyBytes, LoadContext};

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
}

impl Sound {
    pub fn bytes(&self) -> &Arc<[u8]> {
        &self.bytes
    }

    pub fn format(&self) -> SoundFormat {
        self.format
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
        let format = if context.path().extension().eq_ignore_ascii_case("wav") {
            let reader = hound::WavReader::new(Cursor::new(bytes))
                .map_err(|cause| error(cause.to_string()))?;
            let spec = reader.spec();
            if spec.channels == 0 || spec.sample_rate == 0 {
                return Err(error(
                    "a WAV needs channels and a positive sample rate".into(),
                ));
            }
            let supported = matches!(
                (spec.sample_format, spec.bits_per_sample),
                (hound::SampleFormat::Int, 8 | 16 | 24 | 32) | (hound::SampleFormat::Float, 32)
            );
            if !supported {
                return Err(error(format!(
                    "unsupported WAV sample format {:?} with {} bits",
                    spec.sample_format, spec.bits_per_sample
                )));
            }
            SoundFormat::Wav
        } else {
            let reader = lewton::inside_ogg::OggStreamReader::new(Cursor::new(bytes))
                .map_err(|cause| error(cause.to_string()))?;
            if reader.ident_hdr.audio_channels == 0 || reader.ident_hdr.audio_sample_rate == 0 {
                return Err(error(
                    "an Ogg needs channels and a positive sample rate".into(),
                ));
            }
            SoundFormat::Ogg
        };
        context.set_asset(Sound {
            bytes: Arc::from(bytes),
            format,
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
