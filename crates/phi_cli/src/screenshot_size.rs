use phi_engine::prelude::HeadlessRenderer;

/// Reads the value of `--size`, such as `1920x1080`, as a width and a height in pixels.
pub fn parse_screenshot_size(text: &str) -> Result<(u32, u32), String> {
    let min = HeadlessRenderer::MIN_SIDE;
    let size = text.split_once('x').and_then(|(width, height)| {
        let width: u32 = width.parse().ok()?;
        let height: u32 = height.parse().ok()?;
        (width >= min && height >= min).then_some((width, height))
    });
    size.ok_or_else(|| {
        format!(
            "--size needs WIDTHxHEIGHT in pixels, each {min} or more, such as 1920x1080, and not '{text}'"
        )
    })
}
