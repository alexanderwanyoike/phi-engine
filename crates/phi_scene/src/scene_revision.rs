/// Identifies the loaded scene across frame boundaries.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SceneRevision(u64);

impl SceneRevision {
    pub(crate) fn record_load(&mut self) {
        self.0 = self.0.wrapping_add(1);
    }
}
