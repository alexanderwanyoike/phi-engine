/// Layer names in bit order, from the first layer to the last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollisionLayerNames(pub Vec<String>);

pub(super) const DEFAULT_LAYER: &str = "default";

impl Default for CollisionLayerNames {
    fn default() -> Self {
        Self(vec![DEFAULT_LAYER.to_owned()])
    }
}
