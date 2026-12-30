use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Transform2DOverride, Transform3DOverride};

/// A prefab path and the values that replace fields on its root entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefabInstanceNode {
    pub prefab: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// With no value, the root keeps `hidden` of the prefab file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform2d: Option<Transform2DOverride>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<Transform3DOverride>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub props: BTreeMap<String, Map<String, Value>>,
}
