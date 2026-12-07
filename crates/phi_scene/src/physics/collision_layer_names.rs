/// Layer names in bit order, from the first layer to the last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollisionLayerNames(pub Vec<String>);

impl Default for CollisionLayerNames {
    fn default() -> Self {
        Self(vec!["default".to_owned()])
    }
}
