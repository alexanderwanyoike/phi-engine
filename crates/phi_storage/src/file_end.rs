use crate::write_end::WriteEnd;
use crate::write_state::WriteState;

/// The result of one write.
#[derive(Debug)]
#[cfg_attr(
    target_arch = "wasm32",
    expect(dead_code, reason = "a page ends each write at once")
)]
pub(crate) enum FileEnd {
    Save(WriteEnd),
    Settings(WriteState),
}
