use std::path::PathBuf;

/// The place that a game gets its scripts from.
#[derive(Debug, Clone)]
pub enum ScriptSource {
    /// The entry file of the scripts. The runtime bundles it, and loads it again after each change.
    Watched(PathBuf),
}
