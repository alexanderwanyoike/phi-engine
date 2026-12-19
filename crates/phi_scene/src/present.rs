use serde::{Deserialize, Deserializer};

/// Keeps a null value apart from a missing field, which `default` gives as `None`.
pub(crate) fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}
