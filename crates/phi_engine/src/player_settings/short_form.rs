/// Gives a value for the settings file, so that the file has `1.1` and not `1.100000023841858`.
pub(super) fn short_form(value: f32) -> f64 {
    value.to_string().parse().unwrap_or(f64::from(value))
}
