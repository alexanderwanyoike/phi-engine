// The page header of RFC 3533, section 6.
const CAPTURE_PATTERN: &[u8] = b"OggS";
const VERSION: usize = 4;
const GRANULE_POSITION: std::ops::Range<usize> = 6..14;
const SEGMENT_COUNT: usize = 26;
const HEADER_LENGTH: usize = 27;

/// The length in frames of an Ogg Vorbis file, with no decode. The granule position of the last
/// page is the frame count, so the padding of the last packet is not part of it.
pub(crate) fn ogg_length(bytes: &[u8]) -> Result<usize, String> {
    let last_page = (0..bytes.len().saturating_sub(HEADER_LENGTH - 1))
        .rev()
        .find(|&start| ends_the_file(bytes, start))
        .ok_or("an Ogg needs a complete page at its end")?;
    let granule = &bytes[last_page..][GRANULE_POSITION];
    let granule = i64::from_le_bytes(granule.try_into().expect("a granule position has 8 bytes"));
    usize::try_from(granule)
        .map_err(|_| format!("the last Ogg page has no frame count ({granule})"))
}

/// A page that starts at `start` and whose segments end at the end of the file.
fn ends_the_file(bytes: &[u8], start: usize) -> bool {
    let header = &bytes[start..];
    if !header.starts_with(CAPTURE_PATTERN) || header[VERSION] != 0 {
        return false;
    }
    let segments = usize::from(header[SEGMENT_COUNT]);
    let Some(table) = header.get(HEADER_LENGTH..HEADER_LENGTH + segments) else {
        return false;
    };
    let body: usize = table.iter().map(|&length| usize::from(length)).sum();
    HEADER_LENGTH + segments + body == header.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_files::wav_samples;

    #[test]
    fn the_length_of_an_ogg_is_the_granule_position_of_its_last_page() {
        let length = ogg_length(include_bytes!("../tests/fixtures/tone.ogg")).unwrap();
        assert_eq!(length, 1103);
    }

    #[test]
    fn the_length_of_a_file_with_many_pages_comes_from_the_page_at_the_end() {
        let music = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/web/fixtures/music/assets/sounds/cool-adventure.ogg"
        ))
        .unwrap();
        assert_eq!(ogg_length(&music).unwrap(), 4_779_871);
    }

    #[test]
    fn bytes_with_no_ogg_page_at_the_end_are_an_error() {
        assert!(ogg_length(&wav_samples(1, &[0])).is_err());
        let mut cut = include_bytes!("../tests/fixtures/tone.ogg").to_vec();
        cut.pop();
        assert!(ogg_length(&cut).is_err());
    }
}
