use serde::de::{self, IntoDeserializer, Visitor};
use serde::forward_to_deserialize_any;

use super::EffectFieldError;

/// The key of an object that `EffectValue` reads. `serde_path_to_error` puts this key in the
/// path of an error that the key gives, so the error gets a mark.
pub(crate) struct EffectKey<'de>(pub(crate) &'de str);

impl<'de> de::Deserializer<'de> for EffectKey<'de> {
    type Error = EffectFieldError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor
            .visit_borrowed_str(self.0)
            .map_err(EffectFieldError::with_key_in_path)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option
        unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier
        ignored_any
    }
}

impl<'de> IntoDeserializer<'de, EffectFieldError> for EffectKey<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}
