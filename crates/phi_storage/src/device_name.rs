/// True for a name that Windows keeps for a device, in any case. A file with this name and an
/// extension is also the device.
/// https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file
pub(crate) fn is_device_name(name: &str) -> bool {
    let name = name.to_ascii_uppercase();
    let is_port = |port: &str| {
        matches!(
            port,
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "\u{b9}" | "\u{b2}" | "\u{b3}"
        )
    };
    matches!(name.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"]
            .iter()
            .any(|kind| name.strip_prefix(kind).is_some_and(is_port))
}
