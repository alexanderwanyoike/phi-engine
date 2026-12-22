//! The name hints of the error messages: the nearest known name of a misspelled one, and the
//! list of the known names.

mod nearest_name;

pub use nearest_name::{known_names_hint, nearest_name};
