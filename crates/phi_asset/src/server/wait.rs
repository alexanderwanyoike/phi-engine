use super::AssetServer;
use crate::{AssetPath, LoadState};

impl AssetServer {
    pub fn wait_held(&mut self, timeout: std::time::Duration) -> Result<(), crate::WaitError> {
        let paths: Vec<_> = self.held.iter().cloned().collect();
        self.wait_ready(&paths, timeout)
    }

    pub fn wait_ready(
        &mut self,
        paths: &[AssetPath],
        timeout: std::time::Duration,
    ) -> Result<(), crate::WaitError> {
        let deadline = std::time::Instant::now() + timeout;
        loop {
            self.poll();
            let mut waiting = false;
            let mut failure = None;
            for path in paths {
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
                return Err(crate::WaitError::Timeout);
            }
            self.reader.wait(left);
        }
    }
}
