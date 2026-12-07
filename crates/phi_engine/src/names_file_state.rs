/// The state of `phi-names.d.ts` in a project, compared with the names of the project now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamesFileState {
    /// The file has the names of the project.
    Current,
    /// The file has a different text, such as the names before a change to `phi.toml`.
    Stale,
    /// The project has no file.
    Missing,
    /// The scripts entry is not a TypeScript file, so the project has no names file.
    NotTypeScript,
}
