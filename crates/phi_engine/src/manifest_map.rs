use serde::de::{self, DeserializeSeed};

use crate::manifest_field_error::ManifestFieldError;
use crate::manifest_key::ManifestKey;
use crate::manifest_value::ManifestValue;

/// The entries of a table that `ManifestValue` reads.
///
/// A type such as `AudioSettings` makes its error after its value is read, with `try_from`, so
/// only the entry can give that error the place of its value.
pub(crate) struct ManifestMap<'de, I: Iterator<Item = (ManifestKey<'de>, ManifestValue<'de>)>> {
    entries: I,
    value: Option<ManifestValue<'de>>,
}

impl<'de, I: Iterator<Item = (ManifestKey<'de>, ManifestValue<'de>)>> ManifestMap<'de, I> {
    pub(crate) fn new(entries: I) -> Self {
        Self {
            entries,
            value: None,
        }
    }
}

impl<'de, I: Iterator<Item = (ManifestKey<'de>, ManifestValue<'de>)>> de::MapAccess<'de>
    for ManifestMap<'de, I>
{
    type Error = ManifestFieldError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        let Some((key, value)) = self.entries.next() else {
            return Ok(None);
        };
        self.value = Some(value);
        seed.deserialize(key).map(Some)
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        let value = self
            .value
            .take()
            .expect("serde reads a value only after its key");
        let span = value.span();
        seed.deserialize(value).map_err(|error| error.or_span(span))
    }
}
