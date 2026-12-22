use image::RgbaImage;

/// The limits allow the rounding of other GPUs and drivers, and fail a small colour change of
/// the whole picture.
const MEAN_RGB_LIMIT: f64 = 1.0;
const LARGE_CHANNEL_DELTA: u8 = 16;
const CHANGED_PIXEL_FRACTION_LIMIT: f64 = 0.01;

/// Adds a failure for `file` when `actual` differs from `reference` by more than the limits.
pub fn compare_images(
    file: &str,
    actual: &RgbaImage,
    reference: &RgbaImage,
    failures: &mut Vec<String>,
) {
    assert_eq!(actual.dimensions(), reference.dimensions(), "{file}");
    let mut rgb_delta = 0u64;
    let mut changed_pixels = 0u64;
    for (actual, reference) in actual.pixels().zip(reference.pixels()) {
        let delta = [0, 1, 2].map(|channel| actual[channel].abs_diff(reference[channel]));
        rgb_delta += delta.into_iter().map(u64::from).sum::<u64>();
        if delta.into_iter().any(|value| value > LARGE_CHANNEL_DELTA) {
            changed_pixels += 1;
        }
    }
    let (width, height) = actual.dimensions();
    let pixel_count = f64::from(width * height);
    let mean_delta = rgb_delta as f64 / (pixel_count * 3.0);
    let changed_fraction = changed_pixels as f64 / pixel_count;
    if mean_delta > MEAN_RGB_LIMIT || changed_fraction > CHANGED_PIXEL_FRACTION_LIMIT {
        failures.push(format!(
            "{file}: mean RGB delta {mean_delta:.2} (limit {MEAN_RGB_LIMIT:.2}); pixels with a channel delta above {LARGE_CHANNEL_DELTA}: {:.2}% (limit {:.2}%)",
            changed_fraction * 100.0,
            CHANGED_PIXEL_FRACTION_LIMIT * 100.0,
        ));
    }
}
