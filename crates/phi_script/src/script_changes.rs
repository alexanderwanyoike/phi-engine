/// The count of changes to the script files of a desktop game. The project watch records each
/// change, and the scripts load again when the count is new. Without a record, such as in a
/// test without a project folder, the scripts load once.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScriptChanges {
    revision: u64,
}

impl ScriptChanges {
    /// Records a change to a script file.
    pub fn record(&mut self) {
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn revision(self) -> u64 {
        self.revision
    }
}
