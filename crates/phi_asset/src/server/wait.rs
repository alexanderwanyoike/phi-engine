use super::AssetServer;
use crate::{AssetPath, LoadState, WaitError};

const HELD_LOAD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);

impl AssetServer {
    /// Completes the held loads. A failed file has already reported its error.
    pub fn complete_held(&mut self) -> Result<(), WaitError> {
        match self.wait_held(HELD_LOAD_TIMEOUT) {
            Ok(()) | Err(WaitError::Failed(_)) => Ok(()),
            Err(error) => Err(error),
        }
    }

    pub fn wait_held(&mut self, timeout: std::time::Duration) -> Result<(), crate::WaitError> {
        self.wait(self.held.iter().cloned().collect(), true, timeout)
    }

    pub fn wait_ready(
        &mut self,
        paths: &[AssetPath],
        timeout: std::time::Duration,
    ) -> Result<(), crate::WaitError> {
        self.wait(paths.to_vec(), false, timeout)
    }

    fn wait(
        &mut self,
        mut paths: Vec<AssetPath>,
        include_links: bool,
        timeout: std::time::Duration,
    ) -> Result<(), crate::WaitError> {
        let deadline = std::time::Instant::now() + timeout;
        loop {
            self.poll();
            if include_links {
                self.include_asset_links(&mut paths);
            }
            let mut waiting = false;
            let mut failure = None;
            for path in &paths {
                match self.state(path) {
                    Some(LoadState::Ready) => {}
                    Some(LoadState::Failed(error)) => {
                        failure.get_or_insert_with(|| crate::WaitError::Failed(error.clone()));
                    }
                    Some(LoadState::Loading) => waiting = true,
                    None => return Err(crate::WaitError::NotRequested(path.clone())),
                }
            }
            if !waiting {
                return failure.map_or(Ok(()), Err);
            }
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            if left.is_zero() {
                return Err(crate::WaitError::Timeout(timeout));
            }
            self.reader.wait(left);
        }
    }
}
