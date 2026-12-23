use std::io::{self, Write};

use serde::Serialize;

/// Sends one message as one line.
pub(crate) fn write_line(writer: &mut impl Write, message: &impl Serialize) -> io::Result<()> {
    writeln!(writer, "{}", serde_json::to_string(message)?)
}
