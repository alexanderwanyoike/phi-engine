use std::fmt;

use serde::de::{DeserializeSeed, Error, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::{Map, Number, Value};

/// A JSON value with no object that has a key two times. A `serde_json::Value` keeps the last
/// value of such a key, and serde_json has no option to refuse it, so a typo or a bad merge in a
/// scene or prefab file would lose a value with no error. This visitor builds the value as the
/// `Value` visitor of serde_json does, and refuses the second key with its JSON path. On a
/// serde_json parser the error also gets the line and column of that key.
pub(crate) struct UniqueKeysJson(pub(crate) Value);

impl<'de> Deserialize<'de> for UniqueKeysJson {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        ValueAt(&JsonPath::Root(""))
            .deserialize(deserializer)
            .map(Self)
    }
}

/// Parses `text`, the value at `path` in a larger document, with no key two times in an object.
/// The lines of an error count from the start of `text`.
pub(crate) fn parse_at(text: &str, path: &str) -> serde_json::Result<Value> {
    let mut json = serde_json::Deserializer::from_str(text);
    let value = ValueAt(&JsonPath::Root(path)).deserialize(&mut json)?;
    json.end()?;
    Ok(value)
}

/// The place of a value in the document. A parent keeps its children's paths, so a path is
/// made as text only for an error.
enum JsonPath<'a> {
    /// The value that the parse starts at, with its path in the file. The root of a file has
    /// an empty path.
    Root(&'a str),
    Key(&'a JsonPath<'a>, &'a str),
    Index(&'a JsonPath<'a>, usize),
}

impl fmt::Display for JsonPath<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Root(path) => formatter.write_str(path),
            Self::Key(JsonPath::Root(""), key) => formatter.write_str(key),
            Self::Key(parent, key) => write!(formatter, "{parent}.{key}"),
            Self::Index(parent, index) => write!(formatter, "{parent}[{index}]"),
        }
    }
}

struct ValueAt<'a>(&'a JsonPath<'a>);

impl<'de> DeserializeSeed<'de> for ValueAt<'_> {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for ValueAt<'_> {
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any valid JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(Value::Number(value.into()))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        Ok(Number::from_f64(value).map_or(Value::Null, Value::Number))
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_string<E>(self, value: String) -> Result<Value, E> {
        Ok(Value::String(value))
    }

    fn visit_none<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        self.deserialize(deserializer)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<Value, A::Error> {
        let mut values = Vec::new();
        while let Some(value) =
            items.next_element_seed(ValueAt(&JsonPath::Index(self.0, values.len())))?
        {
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<Value, A::Error> {
        let mut object = Map::new();
        while let Some(key) = entries.next_key::<String>()? {
            let path = JsonPath::Key(self.0, &key);
            if object.contains_key(&key) {
                return Err(A::Error::custom(format!(
                    "{path}: the object has the key \"{key}\" two times"
                )));
            }
            let value = entries.next_value_seed(ValueAt(&path))?;
            object.insert(key, value);
        }
        Ok(Value::Object(object))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(json: &str) -> Result<Value, String> {
        serde_json::from_str::<UniqueKeysJson>(json)
            .map(|json| json.0)
            .map_err(|error| error.to_string())
    }

    #[test]
    fn a_document_with_each_key_one_time_is_the_value_of_serde_json() {
        let json = r#"{"b":[1,-2,0.5,"x",null,true,{"a":{}}],"a":{"c":[]}}"#;
        let value = parse(json).unwrap();
        assert_eq!(value, serde_json::from_str::<Value>(json).unwrap());
        assert_eq!(value.to_string(), json, "the keys keep their order");
    }

    #[test]
    fn a_key_two_times_gives_its_path_and_its_line() {
        assert_eq!(
            parse("{\"a\": 1,\n \"a\": 2}"),
            Err("a: the object has the key \"a\" two times at line 2 column 4".to_owned())
        );
        assert_eq!(
            parse(r#"{"list": [{}, {"x": {"y": 1, "y": 2}}]}"#),
            Err(
                "list[1].x.y: the object has the key \"y\" two times at line 1 column 32"
                    .to_owned()
            )
        );
    }

    #[test]
    fn a_part_of_a_document_gives_the_path_from_its_place() {
        assert_eq!(
            parse_at(r#"{"children": [{"name": "a", "name": "b"}]}"#, "root")
                .map_err(|error| error.to_string()),
            Err(
                "root.children[0].name: the object has the key \"name\" two times at line 1 column 34"
                    .to_owned()
            )
        );
    }
}
