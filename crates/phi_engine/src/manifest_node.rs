use toml_edit::{Item, Table, Value};

/// The part of the TOML document that a `ManifestValue` reads.
#[derive(Clone, Copy)]
pub(crate) enum ManifestNode<'de> {
    Item(&'de Item),
    Value(&'de Value),
    Table(&'de Table),
}
