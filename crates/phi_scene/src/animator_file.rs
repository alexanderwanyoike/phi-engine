use std::collections::BTreeMap;
use std::fmt;
use std::marker::PhantomData;

use serde::de::{Error as _, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::ModelPath;

/// Marker names and their times, by clip name.
pub type ClipMarkerTimes = BTreeMap<String, BTreeMap<String, MarkerTimes>>;

/// The `animator` field of a model placement.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnimatorFile {
    /// Clip name, then marker name. Clips of the placed model.
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "clip_markers"
    )]
    pub markers: ClipMarkerTimes,
    /// Clip file, then clip name, then marker name. Clips of other files (the `from` option of play).
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "clip_files"
    )]
    pub clip_files: BTreeMap<ModelPath, ClipMarkerTimes>,
}

/// One time or a list of times, in seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MarkerTimes {
    One(f32),
    Many(Vec<f32>),
}

impl MarkerTimes {
    pub fn as_slice(&self) -> &[f32] {
        match self {
            Self::One(time) => std::slice::from_ref(time),
            Self::Many(times) => times,
        }
    }
}

/// A map that refuses a key two times. A plain map keeps the last value of the key, so a
/// marker time would go with no error.
struct UniqueKeys<K, V>(BTreeMap<K, V>);

impl<'de, K, V> Deserialize<'de> for UniqueKeys<K, V>
where
    K: Deserialize<'de> + Ord + fmt::Display,
    V: Deserialize<'de>,
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Keys<K, V>(PhantomData<(K, V)>);

        impl<'de, K, V> Visitor<'de> for Keys<K, V>
        where
            K: Deserialize<'de> + Ord + fmt::Display,
            V: Deserialize<'de>,
        {
            type Value = UniqueKeys<K, V>;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("a map with each name one time")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
                let mut entries = BTreeMap::new();
                while let Some(key) = map.next_key::<K>()? {
                    if entries.contains_key(&key) {
                        return Err(M::Error::custom(format!("has the name {key} two times.")));
                    }
                    let value = map.next_value()?;
                    entries.insert(key, value);
                }
                Ok(UniqueKeys(entries))
            }
        }

        deserializer.deserialize_map(Keys(PhantomData))
    }
}

type UniqueClips = UniqueKeys<String, UniqueKeys<String, MarkerTimes>>;

fn plain(clips: UniqueClips) -> ClipMarkerTimes {
    clips
        .0
        .into_iter()
        .map(|(clip, markers)| (clip, markers.0))
        .collect()
}

fn clip_markers<'de, D: Deserializer<'de>>(deserializer: D) -> Result<ClipMarkerTimes, D::Error> {
    UniqueClips::deserialize(deserializer).map(plain)
}

fn clip_files<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<ModelPath, ClipMarkerTimes>, D::Error> {
    let files = UniqueKeys::<ModelPath, UniqueClips>::deserialize(deserializer)?;
    Ok(files
        .0
        .into_iter()
        .map(|(file, clips)| (file, plain(clips)))
        .collect())
}
