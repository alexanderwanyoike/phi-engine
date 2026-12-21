#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use kira::sound::streaming::Decoder;

    use super::*;
    use crate::decode;

    const TONE: &[u8] = include_bytes!("../tests/fixtures/tone.ogg");

    fn all_frames(decoder: &mut OggDecoder) -> Vec<kira::Frame> {
        let mut frames = Vec::new();
        loop {
            let chunk = decoder.decode().unwrap();
            if chunk.is_empty() && frames.len() == decoder.num_frames() {
                return frames;
            }
            frames.extend(chunk);
        }
    }

    #[test]
    fn the_decoder_gives_the_frames_up_to_the_length_of_the_last_page() {
        let mut decoder = OggDecoder::new(Arc::from(TONE)).unwrap();
        assert_eq!((decoder.sample_rate(), decoder.num_frames()), (22050, 1103));
        let frames = all_frames(&mut decoder);
        assert_eq!(&frames[..], &decode::ogg(TONE).unwrap().frames[..]);
        assert!(decoder.decode().unwrap().is_empty());
    }

    #[test]
    fn a_seek_to_0_gives_the_first_frames_again() {
        let mut decoder = OggDecoder::new(Arc::from(TONE)).unwrap();
        let first = all_frames(&mut decoder);
        assert_eq!(decoder.seek(0).unwrap(), 0);
        assert_eq!(all_frames(&mut decoder), first);
    }

    #[test]
    fn wav_bytes_are_not_an_ogg_stream() {
        let wav = crate::test_files::wav_samples(1, &[0]);
        assert!(OggDecoder::new(Arc::from(wav)).is_err());
    }
}
