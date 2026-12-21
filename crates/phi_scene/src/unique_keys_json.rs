use std::collections::HashSet;
use std::fmt;

use serde::de::{DeserializeSeed, Deserializer, Error, MapAccess, SeqAccess, Visitor};

/// The error of the first key that an object of the JSON file `json` has two times, with its
/// JSON path, line and column. A `serde_json::Value` keeps the last value of such a key, and
/// serde_json has no option to refuse it, so a typo or a bad merge in a scene or prefab file
/// would lose a value with no error. A syntax error gives `None`, as the typed parse of the file
/// reports it with the path of its field.
pub(crate) fn duplicate_key(json: &[u8]) -> Option<serde_json::Error> {
    let mut parser = serde_json::Deserializer::from_slice(json);
    let error = KeysAt(&JsonPath::Root).deserialize(&mut parser).err()?;
    error.is_data().then_some(error)
}

/// The place of a value in the document. A parent keeps its children's paths, so a path is
/// made as text only for an error.
enum JsonPath<'a> {
    Root,
    Key(&'a JsonPath<'a>, &'a str),
    Index(&'a JsonPath<'a>, usize),
}

impl fmt::Display for JsonPath<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Root => Ok(()),
            // A key such as "b.c" would read as more than one key, so it gets quotes.
            Self::Key(parent, key) if key.is_empty() || key.contains(['.', '[', ']', '"']) => {
                let quoted = serde_json::to_string(key).map_err(|_| fmt::Error)?;
                write!(formatter, "{parent}[{quoted}]")
            }
            Self::Key(JsonPath::Root, key) => formatter.write_str(key),
            Self::Key(parent, key) => write!(formatter, "{parent}.{key}"),
            Self::Index(parent, index) => write!(formatter, "{parent}[{index}]"),
        }
    }
}

/// Visits each value of a document and refuses the second of two equal keys in an object.
/// The visitor follows the `ValueVisitor` of serde_json 1.0 (MIT or Apache 2.0), which accepts
/// each kind of JSON value:
/// https://github.com/serde-rs/json/blob/v1.0.154/src/value/de.rs
struct KeysAt<'a>(&'a JsonPath<'a>);

impl<'de> DeserializeSeed<'de> for KeysAt<'_> {
    type Value = ();

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<(), D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for KeysAt<'_> {
    type Value = ();

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any valid JSON value")
    }

    fn visit_bool<E>(self, _: bool) -> Result<(), E> {
        Ok(())
    }

    fn visit_i64<E>(self, _: i64) -> Result<(), E> {
        Ok(())
    }

    fn visit_u64<E>(self, _: u64) -> Result<(), E> {
        Ok(())
    }

    fn visit_f64<E>(self, _: f64) -> Result<(), E> {
        Ok(())
    }

    fn visit_str<E>(self, _: &str) -> Result<(), E> {
        Ok(())
    }

    fn visit_unit<E>(self) -> Result<(), E> {
        Ok(())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut items: A) -> Result<(), A::Error> {
        let mut index = 0;
        while items
            .next_element_seed(KeysAt(&JsonPath::Index(self.0, index)))?
            .is_some()
        {
            index += 1;
        }
        Ok(())
    }

    fn visit_map<A: MapAccess<'de>>(self, mut entries: A) -> Result<(), A::Error> {
        let mut keys = HashSet::new();
        while let Some(key) = entries.next_key::<String>()? {
            let path = JsonPath::Key(self.0, &key);
            if keys.contains(&key) {
                return Err(A::Error::custom(format!(
                    "{path}: the object has the key \"{key}\" two times"
                )));
            }
            entries.next_value_seed(KeysAt(&path))?;
            keys.insert(key);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(json: &str) -> Option<String> {
        duplicate_key(json.as_bytes()).map(|error| error.to_string())
    }

    #[test]
    fn a_document_with_each_key_one_time_passes() {
        assert_eq!(
            check(r#"{"b":[1,-2,0.5,"x",null,true,{"a":{}}],"a":{"c":[]}}"#),
            None
        );
    }

    #[test]
    fn a_key_two_times_gives_its_path_and_its_line() {
        assert_eq!(
            check("{\"a\": 1,\n \"a\": 2}"),
            Some("a: the object has the key \"a\" two times at line 2 column 4".to_owned())
        );
        assert_eq!(
            check(r#"{"list": [{}, {"x": {"y": 1, "y": 2}}]}"#),
            Some(
                "list[1].x.y: the object has the key \"y\" two times at line 1 column 32"
                    .to_owned()
            )
        );
    }

    #[test]
    fn an_escaped_key_is_the_same_key_as_its_text() {
        assert_eq!(
            check(r#"{"a": 1, "\u0061": 2}"#),
            Some("a: the object has the key \"a\" two times at line 1 column 17".to_owned())
        );
    }

    #[test]
    fn a_key_with_a_dot_or_a_bracket_is_quoted_in_the_path() {
        assert_eq!(
            check(r#"{"a": {"b.c": 1, "b.c": 2}}"#),
            Some(
                "a[\"b.c\"]: the object has the key \"b.c\" two times at line 1 column 22"
                    .to_owned()
            )
        );
        assert_eq!(
            check(r#"{"x[0]": 1, "x[0]": 2}"#),
            Some(
                "[\"x[0]\"]: the object has the key \"x[0]\" two times at line 1 column 18"
                    .to_owned()
            )
        );
    }

    #[test]
    fn a_syntax_error_is_left_to_the_typed_parse() {
        assert_eq!(check(r#"{"a": tru}"#), None);
        assert_eq!(check(r#"{"a": 1,}"#), None);
    }
}
