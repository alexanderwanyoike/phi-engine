/// The lines that `draw` logs.
pub fn log_lines(draw: impl FnOnce()) -> Vec<String> {
    phi_test_log::log_text(draw)
        .lines()
        .map(str::to_owned)
        .collect()
}
