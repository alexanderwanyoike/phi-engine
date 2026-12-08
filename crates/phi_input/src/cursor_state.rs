use serde::Serialize;

/// The cursor that the player has now, including a lock that waits for the host.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CursorState {
    #[default]
    Free,
    Hidden,
    Locked,
    Pending,
}
