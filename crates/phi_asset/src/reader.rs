use std::collections::BTreeMap;
use std::sync::Arc;

use crate::{AssetPath, ReadError};

pub type ReadResult = (AssetPath, Result<Vec<u8>, ReadError>);

/// Starts reads without blocking the game and returns completed reads on request.
pub trait FileReader: 'static {
    fn start(&mut self, path: &AssetPath);
    fn poll(&mut self) -> Vec<ReadResult>;

    /// The desktop reader uses its worker for decoding. Single-threaded readers run the job here.
    fn run(&mut self, job: Box<dyn FnOnce() + Send>) -> Result<(), ReadError> {
        job();
        Ok(())
    }

    /// Waits for results when the caller has no game frame to run.
    fn wait(&mut self, _timeout: std::time::Duration) {}
}

/// A reader with files that tests can change without a filesystem.
#[derive(Debug, Clone, Default)]
pub struct MemoryReader {
    files: Arc<std::sync::Mutex<BTreeMap<AssetPath, Vec<u8>>>>,
    ready: Vec<ReadResult>,
}

impl MemoryReader {
    pub fn insert(&self, path: &str, bytes: Vec<u8>) -> Result<(), crate::AssetPathError> {
        let path = AssetPath::new(path)?.without_label();
        self.files
            .lock()
            .expect("memory files lock poisoned")
            .insert(path, bytes);
        Ok(())
    }
}

impl FileReader for MemoryReader {
    fn start(&mut self, path: &AssetPath) {
        let result = self
            .files
            .lock()
            .expect("memory files lock poisoned")
            .get(path)
            .cloned()
            .ok_or(ReadError::Missing);
        self.ready.push((path.clone(), result));
    }

    fn poll(&mut self) -> Vec<ReadResult> {
        std::mem::take(&mut self.ready)
    }
}
