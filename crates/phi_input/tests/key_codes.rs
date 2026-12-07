//! Tests that `KeyCode::ALL` lists each key once, in the order of the enum.

use phi_input::KeyCode;
use serde::de::value::Error;
use serde::de::{Error as _, Visitor};
use serde::{forward_to_deserialize_any, Deserialize, Deserializer};

/// A deserializer that only reads the variant names that serde gives for an enum. Thus the
/// test gets all the variants of `KeyCode` from the enum itself, not from a second list.
#[derive(Default)]
struct VariantNames(&'static [&'static str]);

impl<'de> Deserializer<'de> for &mut VariantNames {
    type Error = Error;

    fn deserialize_any<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Error> {
        Err(Error::custom("only an enum gives its variant names"))
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        variants: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value, Error> {
        self.0 = variants;
        Err(Error::custom("the variant names are read"))
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf
        option unit unit_struct newtype_struct seq tuple tuple_struct map struct identifier
        ignored_any
    }
}

#[test]
fn key_code_all_has_each_variant_once_in_the_order_of_the_enum() {
    let mut names = VariantNames::default();
    assert!(KeyCode::deserialize(&mut names).is_err());

    let all: Vec<String> = KeyCode::ALL
        .iter()
        .map(|key| match serde_json::to_value(key) {
            Ok(serde_json::Value::String(name)) => name,
            other => panic!("{key:?} must serialize as a name, not {other:?}"),
        })
        .collect();
    assert_eq!(all, names.0);
}
