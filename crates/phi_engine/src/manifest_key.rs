use serde::de::{self, IntoDeserializer, Visitor};
use serde::forward_to_deserialize_any;
use toml_edit::Key;

use crate::manifest_field_error::ManifestFieldError;

/// The key of a table that `ManifestValue` reads. `serde_path_to_error` puts this key in the
/// path of an error that the key gives, so the error gets a mark and the place of the key.
pub(crate) struct ManifestKey<'de>(pub(crate) &'de Key);

impl<'de> de::Deserializer<'de> for ManifestKey<'de> {
    type Error = ManifestFieldError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor
            .visit_borrowed_str(self.0.get())
            .map_err(|error: ManifestFieldError| error.with_key_in_path().or_span(self.0.span()))
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option
        unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier
        ignored_any
    }
}

impl<'de> IntoDeserializer<'de, ManifestFieldError> for ManifestKey<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}
