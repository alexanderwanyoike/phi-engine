use std::io::Cursor;
use std::sync::Arc;

use kira::sound::static_sound::{StaticSoundData, StaticSoundSettings};
use kira::Frame;

pub(crate) fn wav(bytes: &[u8]) -> Result<StaticSoundData, String> {
    let mut reader =
        hound::WavReader::new(Cursor::new(bytes)).map_err(|cause| cause.to_string())?;
    let spec = reader.spec();
    if spec.channels == 0 || spec.sample_rate == 0 {
        return Err("a WAV needs channels and a positive sample rate".into());
    }
    let samples: Result<Vec<f32>, _> = match (spec.sample_format, spec.bits_per_sample) {
        (hound::SampleFormat::Int, bits @ (8 | 16 | 24 | 32)) => {
            let full_scale = (1_u64 << (bits - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|sample| sample.map(|sample| sample as f32 / full_scale))
                .collect()
        }
        (hound::SampleFormat::Float, 32) => reader.samples::<f32>().collect(),
        (format, bits) => {
            return Err(format!(
                "unsupported WAV sample format {format:?} with {bits} bits"
            ))
        }
    };
    let samples = samples.map_err(|cause| cause.to_string())?;
    Ok(sound_data(&samples, spec.channels, 1, spec.sample_rate))
}

pub(crate) fn ogg(bytes: &[u8]) -> Result<StaticSoundData, String> {
    let mut reader = lewton::inside_ogg::OggStreamReader::new(Cursor::new(bytes))
        .map_err(|cause| cause.to_string())?;
    let channels = u16::from(reader.ident_hdr.audio_channels);
    let sample_rate = reader.ident_hdr.audio_sample_rate;
    if channels == 0 || sample_rate == 0 {
        return Err("an Ogg needs channels and a positive sample rate".into());
    }
    let mut samples = Vec::new();
    while let Some(packet) = reader
        .read_dec_packet_itl()
        .map_err(|cause| cause.to_string())?
    {
        samples.extend(packet.into_iter().map(|sample| f32::from(sample) / 32768.0));
    }
    // The last packet is padded. The granule position of the last page gives the real end.
    if let Some(end) = reader.get_last_absgp() {
        let end = usize::try_from(end)
            .unwrap_or(usize::MAX)
            .saturating_mul(usize::from(channels));
        samples.truncate(end);
    }
    Ok(sound_data(
        &samples,
        channels,
        ogg_front_right(channels),
        sample_rate,
    ))
}

/// Vorbis I (section 4.3.9) puts the centre between left and right in files with 3, 5, 6, 7 or 8 channels.
fn ogg_front_right(channels: u16) -> usize {
    if matches!(channels, 3 | 5..=8) {
        2
    } else {
        1
    }
}

fn sound_data(samples: &[f32], channels: u16, right: usize, sample_rate: u32) -> StaticSoundData {
    // kira mixes stereo frames. A mono file plays on both sides, and a file with more channels plays its front left and front right.
    let frames: Arc<[Frame]> = if channels == 1 {
        samples.iter().copied().map(Frame::from_mono).collect()
    } else {
        samples
            .chunks_exact(usize::from(channels))
            .map(|frame| Frame::new(frame[0], frame[right]))
            .collect()
    };
    StaticSoundData {
        sample_rate,
        frames,
        settings: StaticSoundSettings::default(),
        slice: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_files::wav_samples;

    #[test]
    fn a_stereo_wav_keeps_its_left_and_right_samples() {
        let data = wav(&wav_samples(2, &[4096, -8192, 16384, 0])).unwrap();
        let frames: Vec<_> = data.frames.iter().map(|f| (f.left, f.right)).collect();
        assert_eq!(frames, [(0.125, -0.25), (0.5, 0.0)]);
    }

    #[test]
    fn a_wav_with_three_channels_plays_its_first_two() {
        let data = wav(&wav_samples(3, &[4096, -8192, 16384, 0, 4096, -8192])).unwrap();
        let frames: Vec<_> = data.frames.iter().map(|f| (f.left, f.right)).collect();
        assert_eq!(frames, [(0.125, -0.25), (0.0, 0.125)]);
    }

    #[test]
    fn an_ogg_decodes_to_the_frame_count_of_its_last_page() {
        let data = ogg(include_bytes!("../tests/fixtures/tone.ogg")).unwrap();
        assert_eq!(data.sample_rate, 22050);
        assert_eq!(data.frames.len(), 1103);
        assert!(data.frames.iter().all(|f| f.left == f.right));
        assert!(data.frames.iter().any(|f| f.left.abs() > 0.01));
    }

    #[test]
    fn an_ogg_takes_its_front_right_channel_from_the_vorbis_channel_order() {
        // Vorbis I, section 4.3.9: three channels are left, centre, right.
        let rights: Vec<_> = (2..=8).map(ogg_front_right).collect();
        assert_eq!(rights, [1, 2, 1, 2, 2, 2, 2]);
    }

    #[test]
    fn wav_bytes_in_an_ogg_file_are_an_error() {
        assert!(ogg(&wav_samples(1, &[0])).is_err());
    }
}
