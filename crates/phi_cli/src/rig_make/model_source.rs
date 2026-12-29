use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use phi_engine::asset::{AssetPath, AssetServer, DirReader};
use phi_engine::scene::{GltfLoader, Model};

use super::error::RigMakeError;

const LOAD_TIMEOUT: Duration = Duration::from_secs(30);

/// A model, read by the glTF loader of the engine.
pub(super) struct ModelSource {
    pub model: Arc<Model>,
}

impl ModelSource {
    pub fn load(project: &Path, file: &str) -> Result<Self, RigMakeError> {
        let reader = DirReader::new(project).map_err(|source| RigMakeError::Io {
            path: project.to_owned(),
            source,
        })?;
        let mut server = AssetServer::new(reader);
        server.add_loader(GltfLoader);
        let handle = server.load::<Model>(file)?;
        server.wait_ready(&[AssetPath::new(file)?], LOAD_TIMEOUT)?;
        let model = server.get(handle).expect("a ready model has a value");
        Ok(Self { model })
    }
}
