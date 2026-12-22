use std::ops::Range;

use serde::de::value::SeqDeserializer;
use serde::de::{self, DeserializeOwned, IntoDeserializer, Visitor};
use serde::forward_to_deserialize_any;
use toml_edit::{ImDocument, Item, Key, Table, Value};

use crate::manifest_error::ManifestError;
use crate::manifest_field_error::ManifestFieldError;
use crate::manifest_key::ManifestKey;
use crate::manifest_map::ManifestMap;

/// Reads the text of `phi.toml`.
pub(crate) fn read_manifest<T: DeserializeOwned>(text: &str) -> Result<T, ManifestError> {
    let document = ImDocument::parse(text)
        .map_err(|error| ManifestError::new(text, error.span(), String::new(), error.message()))?;
    let root = ManifestValue {
        node: Node::Table(document.as_table()),
        fallback: None,
    };
    serde_path_to_error::deserialize(root).map_err(|error| {
        let field = error.inner().clone().at(error.path());
        ManifestError::new(text, field.span, field.path, &field.message)
    })
}

/// Reads a TOML item with `ManifestFieldError` as the error type.
///
/// The error type of `toml` makes the message for an unknown field, so a loader cannot add the
/// nearest name to it. This deserializer lets `ManifestFieldError` make the message, as
/// `EffectValue` of `phi_scene` does for effect files.
pub(crate) struct ManifestValue<'de> {
    node: Node<'de>,
    /// The place of the key, for a table that has no text of its own, such as `input` in
    /// `[input.actions]`.
    fallback: Option<Range<usize>>,
}

#[derive(Clone, Copy)]
enum Node<'de> {
    Item(&'de Item),
    Value(&'de Value),
    Table(&'de Table),
}

impl<'de> ManifestValue<'de> {
    fn of(node: Node<'de>) -> Self {
        Self {
            node,
            fallback: None,
        }
    }

    fn entry((key, item): (&'de Key, &'de Item)) -> (ManifestKey<'de>, Self) {
        let value = Self {
            node: Node::Item(item),
            fallback: key.span(),
        };
        (ManifestKey(key), value)
    }

    pub(crate) fn span(&self) -> Option<Range<usize>> {
        let own = match self.node {
            Node::Item(item) => item.span(),
            Node::Value(value) => value.span(),
            Node::Table(table) => table.span(),
        };
        own.or_else(|| self.fallback.clone())
            .or_else(|| match self.node {
                Node::Item(Item::Table(table)) | Node::Table(table) => first_span(table),
                _ => None,
            })
    }

    fn visit<V: Visitor<'de>>(&self, visitor: V) -> Result<V::Value, ManifestFieldError> {
        match self.node {
            Node::Item(Item::None) => visitor.visit_unit(),
            Node::Item(Item::Value(value)) | Node::Value(value) => visit_value(value, visitor),
            Node::Item(Item::Table(table)) | Node::Table(table) => {
                let entries = table
                    .iter()
                    .filter_map(|(name, _)| table.get_key_value(name))
                    .map(Self::entry);
                visitor.visit_map(ManifestMap::new(entries))
            }
            Node::Item(Item::ArrayOfTables(tables)) => {
                let tables = tables.iter().map(|table| Self::of(Node::Table(table)));
                visit_seq(SeqDeserializer::new(tables), visitor)
            }
        }
    }
}

/// A table that only a dotted header makes, such as `audio` in `[audio.buses]`, has no text of
/// its own, so the text of its first entry gives its place.
fn first_span(table: &Table) -> Option<Range<usize>> {
    table.iter().find_map(|(name, item)| {
        let key = table.key(name).and_then(Key::span);
        key.or_else(|| item.span()).or_else(|| match item {
            Item::Table(table) => first_span(table),
            _ => None,
        })
    })
}

fn visit_value<'de, V: Visitor<'de>>(
    value: &'de Value,
    visitor: V,
) -> Result<V::Value, ManifestFieldError> {
    match value {
        Value::String(text) => visitor.visit_borrowed_str(text.value()),
        Value::Integer(number) => visitor.visit_i64(*number.value()),
        Value::Float(number) => visitor.visit_f64(*number.value()),
        Value::Boolean(flag) => visitor.visit_bool(*flag.value()),
        Value::Datetime(time) => visitor.visit_string(time.value().to_string()),
        Value::Array(items) => {
            let items = items
                .iter()
                .map(|item| ManifestValue::of(Node::Value(item)));
            visit_seq(SeqDeserializer::new(items), visitor)
        }
        Value::InlineTable(table) => {
            let entries = table
                .iter()
                .filter_map(|(name, _)| table.get_key_value(name))
                .map(ManifestValue::entry);
            visitor.visit_map(ManifestMap::new(entries))
        }
    }
}

fn visit_seq<'de, I, V>(
    mut items: SeqDeserializer<I, ManifestFieldError>,
    visitor: V,
) -> Result<V::Value, ManifestFieldError>
where
    I: Iterator<Item = ManifestValue<'de>>,
    V: Visitor<'de>,
{
    let value = visitor.visit_seq(&mut items)?;
    items.end()?;
    Ok(value)
}

impl<'de> de::Deserializer<'de> for ManifestValue<'de> {
    type Error = ManifestFieldError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.visit(visitor)
            .map_err(|error| error.or_span(self.span()))
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.node {
            Node::Item(Item::None) => visitor.visit_none(),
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
        let text = match self.node {
            Node::Item(Item::Value(Value::String(text))) | Node::Value(Value::String(text)) => {
                text.value()
            }
            _ => return self.deserialize_any(visitor),
        };
        visitor
            .visit_enum(text.as_str().into_deserializer())
            .map_err(|error: ManifestFieldError| error.or_span(self.span()))
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf unit
        unit_struct seq tuple tuple_struct map struct identifier ignored_any
    }
}

impl<'de> IntoDeserializer<'de, ManifestFieldError> for ManifestValue<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}
