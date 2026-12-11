use serde::{Deserialize, Serialize};

/// A local offset under a named node of a sibling model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoneAttachment {
    pub model: String,
    pub bone: String,
}
