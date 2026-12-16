use std::sync::atomic::{AtomicU64, Ordering};

use super::AssetServer;

// One counter across servers prevents a replacement from matching an earlier snapshot.
pub(super) fn next() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl AssetServer {
    /// Changes when a path appears or a load starts or finishes, including failures and retries.
    /// The number is not stable between runs.
    pub fn revision(&self) -> u64 {
        self.revision
    }
}
