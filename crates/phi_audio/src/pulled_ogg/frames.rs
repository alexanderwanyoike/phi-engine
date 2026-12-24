use kira::Frame;

use crate::ogg_decoder::{OggDecoder, OggStreamError};

/// The frames of the file in order, one decoded packet at a time. A loop starts the file again
/// after its last frame.
pub(super) struct Frames {
    decoder: OggDecoder,
    looped: bool,
    packet: Vec<Frame>,
    next: usize,
}

impl Frames {
    pub(super) fn new(decoder: OggDecoder, looped: bool) -> Self {
        Self {
            decoder,
            looped,
            packet: Vec::new(),
            next: 0,
        }
    }

    pub(super) fn sample_rate(&self) -> u32 {
        self.decoder.sample_rate()
    }

    /// The next frame, or `None` after the last frame of a one-shot.
    pub(super) fn next(&mut self) -> Result<Option<Frame>, OggStreamError> {
        // A file with no frames would rewind again and again.
        if self.decoder.length() == 0 {
            return Ok(None);
        }
        loop {
            if let Some(&frame) = self.packet.get(self.next) {
                self.next += 1;
                return Ok(Some(frame));
            }
            if self.decoder.finished() {
                if !self.looped {
                    return Ok(None);
                }
                self.decoder.rewind()?;
            }
            // The first audio packet of a Vorbis stream gives no frames.
            self.packet = self.decoder.next_frames()?;
            self.next = 0;
        }
    }
}
