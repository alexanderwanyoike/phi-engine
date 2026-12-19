use serde::de::{
    self,
    value::{MapDeserializer, SeqDeserializer},
    IntoDeserializer, Visitor,
};
use serde::forward_to_deserialize_any;
use serde_json::Value;

use super::effect_key::EffectKey;
use super::EffectFieldError;

/// Reads `value` as `T` and gives the JSON path of a bad field in the error.
pub(crate) fn read_effect<T: de::DeserializeOwned>(value: &Value) -> Result<T, EffectFieldError> {
    serde_path_to_error::deserialize(EffectValue(value))
        .map_err(|error| error.inner().clone().at(error.path()))
}

/// Reads a JSON value with `EffectFieldError` as the error type.
///
/// The error type of `serde_json` makes the message for an unknown field, so a loader cannot add
/// the nearest field name to it. This deserializer lets `EffectFieldError` make the message.
pub(crate) struct EffectValue<'de>(pub(crate) &'de Value);

impl<'de> de::Deserializer<'de> for EffectValue<'de> {
    type Error = EffectFieldError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.0 {
            Value::Null => visitor.visit_unit(),
            Value::Bool(value) => visitor.visit_bool(*value),
            Value::Number(number) => {
                if let Some(value) = number.as_u64() {
                    visitor.visit_u64(value)
                } else if let Some(value) = number.as_i64() {
                    visitor.visit_i64(value)
                } else {
                    let value = number.as_f64().unwrap_or(f64::NAN);
                    // serde casts f64 to f32 with `as`, which gives an infinity, and the checks
                    // of a field cannot see that the file gave a different number.
                    if !(value as f32).is_finite() {
                        return Err(EffectFieldError::new(
                            "",
                            format!("needs a number from -3.4e38 to 3.4e38. It got {value:e}."),
                        ));
                    }
                    visitor.visit_f64(value)
                }
            }
            Value::String(text) => visitor.visit_borrowed_str(text),
            Value::Array(items) => {
                let mut items = SeqDeserializer::new(items.iter().map(EffectValue));
                let value = visitor.visit_seq(&mut items)?;
                items.end()?;
                Ok(value)
            }
            Value::Object(fields) => {
                let mut fields = MapDeserializer::new(
                    fields
                        .iter()
                        .map(|(key, value)| (EffectKey(key), EffectValue(value))),
                );
                let value = visitor.visit_map(&mut fields)?;
                fields.end()?;
                Ok(value)
            }
        }
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.0 {
            Value::Null => visitor.visit_none(),
            _ => visitor.visit_some(self),
        }
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        match self.0 {
            Value::String(text) => visitor.visit_enum(text.as_str().into_deserializer()),
            _ => self.deserialize_any(visitor),
        }
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit
        unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

impl<'de> IntoDeserializer<'de, EffectFieldError> for EffectValue<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}
