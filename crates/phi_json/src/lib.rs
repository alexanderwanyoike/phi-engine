//! The checked parse of the JSON that Phi reads: project files and messages over the wire. It
//! refuses a key that an object has two times, and each error gives the JSON path in one form.

mod parse;
mod path;
mod unique_keys;

pub use parse::{parse, JsonError};
pub use path::{child_path, error_at, path_text, segments_text};
