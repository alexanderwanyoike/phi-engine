/// True for a name that Windows keeps for a device, in any case. A file with this name and an
/// extension is also the device.
/// https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file
pub(crate) fn is_device_name(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    let is_port = |port: &str| {
        let mut port = port.chars();
        let number = port.next();
        matches!(number, Some('0'..='9' | '\u{b9}' | '\u{b2}' | '\u{b3}')) && port.next().is_none()
    };
    matches!(name.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"]
            .iter()
            .any(|kind| name.strip_prefix(kind).is_some_and(is_port))
}
