use crate::write_end::WriteEnd;
use crate::write_state::WriteState;

/// The result of one write.
#[derive(Debug)]
pub(crate) enum FileEnd {
    Save(WriteEnd),
    Settings(WriteState),
}
