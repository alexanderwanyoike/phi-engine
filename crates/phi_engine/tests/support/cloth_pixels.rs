//! Pixel counts of the captures of the cloth test model, which has red tails.

/// The pixels of the red cloth.
pub fn cloth_pixels(picture: &[u8]) -> usize {
    picture
        .chunks_exact(4)
        .filter(|pixel| u16::from(pixel[0]) > u16::from(pixel[1]) + 40)
        .count()
}

pub fn differing_pixels(first: &[u8], second: &[u8]) -> usize {
    first
        .chunks_exact(4)
        .zip(second.chunks_exact(4))
        // More than the noise of the shading between two runs.
        .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 24))
        .count()
}
