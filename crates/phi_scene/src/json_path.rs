use std::fmt::{self, Write};

use serde_path_to_error::{Path, Segment};

/// Writes one key of a JSON path after the path so far. A key such as "b.c" would read as more
/// than one key, so a key with a dot, a bracket or a quote, or an empty key, gets quotes in
/// brackets.
pub(crate) fn write_key(out: &mut impl Write, first: bool, key: &str) -> fmt::Result {
    if key.is_empty() || key.contains(['.', '[', ']', '"']) {
        let quoted = serde_json::to_string(key).map_err(|_| fmt::Error)?;
        write!(out, "[{quoted}]")
    } else if first {
        out.write_str(key)
    } else {
        write!(out, ".{key}")
    }
}

/// The path of a typed serde error, in the same form as the duplicate key check.
pub(crate) fn path_text(path: &Path) -> String {
    let mut text = String::new();
    for segment in path {
        let first = text.is_empty();
        let written = match segment {
            Segment::Seq { index } => write!(text, "[{index}]"),
            Segment::Map { key } | Segment::Enum { variant: key } => {
                write_key(&mut text, first, key)
            }
            Segment::Unknown => write_key(&mut text, first, "?"),
        };
        written.expect("a String takes each write, and a key is valid JSON text");
    }
    text
}
