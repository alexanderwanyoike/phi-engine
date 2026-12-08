/// The physics plugin's interpolation setting for render and script readers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicsInterpolationEnabled(pub bool);

impl Default for PhysicsInterpolationEnabled {
    fn default() -> Self {
        Self(true)
    }
}
