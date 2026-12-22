use std::fmt::{self, Display, Write};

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

/// The path of the value at `key` in the object at `path`.
pub fn child_path(path: &str, key: &str) -> String {
    let mut text = path.to_owned();
    write_key(&mut text, path.is_empty(), key)
        .expect("a String takes each write, and a key is valid JSON text");
    text
}

/// The path of a typed serde error, in the same form as the duplicate key check.
pub fn path_text(path: &Path) -> String {
    segments_text(path.iter())
}

/// The path of these segments of a typed serde error, in the same form as the duplicate key
/// check.
pub(crate) fn segments_text<'a>(segments: impl Iterator<Item = &'a Segment>) -> String {
    let mut text = String::new();
    for segment in segments {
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

/// The path of a typed serde error. When a map key makes the error, `ends_with_key` leaves that
/// key out of the path, because the message of the error names the key.
pub fn error_path(path: &Path, ends_with_key: bool) -> String {
    let keep = path.iter().len().saturating_sub(usize::from(ends_with_key));
    segments_text(path.iter().take(keep))
}

/// The message of a typed serde error with its path first, as serde_path_to_error gives it, but
/// with the path in the form of the duplicate key check.
pub fn error_at(path: &Path, error: impl Display) -> String {
    match known_path(path) {
        known if known.is_empty() => error.to_string(),
        known => format!("{known}: {error}"),
    }
}

/// The path of a typed serde error, or nothing when the error has no known place, as
/// serde_path_to_error does.
pub(crate) fn known_path(path: &Path) -> String {
    if path
        .iter()
        .all(|segment| matches!(segment, Segment::Unknown))
    {
        String::new()
    } else {
        path_text(path)
    }
}
