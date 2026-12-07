/// How `bundle_script` writes the bundle of an entry file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BundleStyle {
    /// The code as Bun writes it by default.
    Readable,
    /// Smaller code, for a download.
    Minified,
}
