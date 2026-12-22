use serde::Serialize;

/// What happened to the data of a slot. The scripts and the agent tools get it in this form.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum SlotState {
    /// The slot has no data.
    New,
    /// The data comes from an earlier run.
    Loaded,
    /// The slot has only damaged data.
    Recovered,
    /// A newer version wrote the data, so the slot takes no save until a delete.
    Newer,
    /// The write of the last save did not end yet.
    Saving,
    Saved,
    Failed {
        reason: String,
    },
}
