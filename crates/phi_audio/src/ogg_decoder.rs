use std::io::Cursor;
use std::sync::Arc;

use kira::Frame;
use lewton::inside_ogg::OggStreamReader;
use thiserror::Error;

use crate::decode::{frames, ogg_front_right};
use crate::ogg_length::ogg_length;

/// Decodes the packets of an Ogg Vorbis file in memory, one packet at a time, and stops at the
/// length of the last page.
pub(crate) struct OggDecoder {
    /// The browser decodes an Ogg one time, so only a stream starts again from the bytes.
    #[cfg(not(target_arch = "wasm32"))]
    bytes: Arc<[u8]>,
    reader: OggStreamReader<Cursor<Arc<[u8]>>>,
    channels: u16,
    length: usize,
    position: usize,
}

#[derive(Debug, Error)]
pub(crate) enum OggStreamError {
    #[error(transparent)]
    Vorbis(#[from] lewton::VorbisError),
    #[error("the Ogg ends before the frame count of its last page")]
    EndedEarly,
    #[error("{0}")]
    Header(String),
}

impl OggDecoder {
    pub(crate) fn new(bytes: Arc<[u8]>) -> Result<Self, OggStreamError> {
        let length = ogg_length(&bytes).map_err(OggStreamError::Header)?;
        let reader = OggStreamReader::new(Cursor::new(Arc::clone(&bytes)))?;
        let channels = u16::from(reader.ident_hdr.audio_channels);
        if channels == 0 || reader.ident_hdr.audio_sample_rate == 0 {
            return Err(OggStreamError::Header(
                "an Ogg needs channels and a positive sample rate".into(),
            ));
        }
        Ok(Self {
            #[cfg(not(target_arch = "wasm32"))]
            bytes,
            reader,
            channels,
            length,
            position: 0,
        })
    }

    pub(crate) fn sample_rate(&self) -> u32 {
        self.reader.ident_hdr.audio_sample_rate
    }

    pub(crate) fn length(&self) -> usize {
        self.length
    }

    pub(crate) fn finished(&self) -> bool {
        self.position >= self.length
    }

    /// The frames of the next packet. After the last frame, the frames are empty.
    pub(crate) fn next_frames(&mut self) -> Result<Vec<Frame>, OggStreamError> {
        if self.finished() {
            return Ok(Vec::new());
        }
        let packet = self
            .reader
            .read_dec_packet_itl()?
            .ok_or(OggStreamError::EndedEarly)?;
        let samples: Vec<f32> = packet
            .into_iter()
            .map(|sample| f32::from(sample) / 32768.0)
            .collect();
        let mut frames = frames(&samples, self.channels, ogg_front_right(self.channels));
        frames.truncate(self.length - self.position);
        self.position += frames.len();
        Ok(frames)
    }

    #[cfg(not(target_arch = "wasm32"))]
    /// Starts again at the first frame. A new reader gives the same frames as the first decode.
    pub(crate) fn rewind(&mut self) -> Result<(), OggStreamError> {
        self.reader = OggStreamReader::new(Cursor::new(Arc::clone(&self.bytes)))?;
        self.position = 0;
        Ok(())
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl kira::sound::streaming::Decoder for OggDecoder {
    type Error = OggStreamError;

    fn sample_rate(&self) -> u32 {
        OggDecoder::sample_rate(self)
    }

    fn num_frames(&self) -> usize {
        self.length
    }

    fn decode(&mut self) -> Result<Vec<Frame>, Self::Error> {
        self.next_frames()
    }

    /// kira accepts an earlier frame than the one it asks for, and decodes on from there. Phi seeks
    /// only to frame 0 (the start and each loop), so a new reader is exact. A seek far into a long
    /// file decodes from the start and is silent until then, so a game seek needs a page seek.
    /// `seek_absgp_pg(0)` goes to byte 0, the header page, so it cannot do the seek to the start.
    fn seek(&mut self, _index: usize) -> Result<usize, Self::Error> {
        self.rewind()?;
        Ok(0)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use kira::sound::streaming::Decoder;

    use super::*;

    const TONE: &[u8] = include_bytes!("../tests/fixtures/tone.ogg");

    /// The first packet gives no frames, so a chunk can be empty. The limit stops a decoder that
    /// gives no more frames before its length.
    fn all_frames(decoder: &mut OggDecoder) -> Vec<kira::Frame> {
        let mut frames = Vec::new();
        for _ in 0..100 {
            if frames.len() >= decoder.num_frames() {
                break;
            }
            frames.extend(decoder.decode().unwrap());
        }
        assert_eq!(frames.len(), decoder.num_frames());
        frames
    }

    /// Every packet of the file, with no stop at the length of the last page.
    fn lewton_frames(bytes: &[u8]) -> Vec<kira::Frame> {
        let mut reader = OggStreamReader::new(Cursor::new(bytes)).unwrap();
        let channels = u16::from(reader.ident_hdr.audio_channels);
        let mut samples = Vec::new();
        while let Some(packet) = reader.read_dec_packet_itl().unwrap() {
            samples.extend(packet.into_iter().map(|sample| f32::from(sample) / 32768.0));
        }
        frames(&samples, channels, ogg_front_right(channels))
    }

    #[test]
    fn the_decoder_gives_the_frames_up_to_the_length_of_the_last_page() {
        let mut decoder = OggDecoder::new(Arc::from(TONE)).unwrap();
        assert_eq!((decoder.sample_rate(), decoder.num_frames()), (22050, 1103));
        let frames = all_frames(&mut decoder);
        let full = lewton_frames(TONE);
        assert_eq!(full.len(), 1536);
        assert_eq!(&frames[..], &full[..1103]);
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
    fn an_ogg_that_ends_before_the_length_of_its_last_page_is_an_error() {
        let bytes = include_bytes!("../tests/fixtures/tone-ends-early.ogg");
        let mut decoder = OggDecoder::new(Arc::from(&bytes[..])).unwrap();
        assert_eq!(decoder.num_frames(), 2000);
        let error = std::iter::repeat_with(|| decoder.decode())
            .take(100)
            .find_map(Result::err)
            .expect("the decoder gives an error after the last packet");
        assert!(matches!(error, OggStreamError::EndedEarly), "{error}");
    }

    #[test]
    fn wav_bytes_are_not_an_ogg_stream() {
        let wav = crate::test_files::wav_samples(1, &[0]);
        assert!(OggDecoder::new(Arc::from(wav)).is_err());
    }
}
