/// Reads the value of `--size`, such as `1920x1080`, as a width and a height in pixels.
pub fn parse_screenshot_size(text: Option<&str>) -> Result<(u32, u32), String> {
    let size = text.and_then(|text| {
        let (width, height) = text.split_once('x')?;
        let width: u32 = width.parse().ok()?;
        let height: u32 = height.parse().ok()?;
        (width > 0 && height > 0).then_some((width, height))
    });
    size.ok_or_else(|| {
        format!(
            "--size needs WIDTHxHEIGHT in pixels above 0, such as 1920x1080, and not '{}'",
            text.unwrap_or_default()
        )
    })
}
