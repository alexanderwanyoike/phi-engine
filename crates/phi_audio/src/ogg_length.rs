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
    fn bytes_with_no_ogg_page_at_the_end_are_an_error() {
        assert!(ogg_length(&wav_samples(1, &[0])).is_err());
        let mut cut = include_bytes!("../tests/fixtures/tone.ogg").to_vec();
        cut.pop();
        assert!(ogg_length(&cut).is_err());
    }
}
