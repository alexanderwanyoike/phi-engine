use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use phi_engine::asset::{AssetPath, AssetServer, DirReader};
use phi_engine::scene::{AnimationClip, GltfLoader, Model};

use super::error::RigMakeError;

const LOAD_TIMEOUT: Duration = Duration::from_secs(30);

/// A model and its clips, read by the glTF loader of the engine.
pub(super) struct ModelSource {
    pub model: Arc<Model>,
    pub clips: Vec<Arc<AnimationClip>>,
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
        let clips = model
            .clips
            .iter()
            .map(|(_, path)| {
                let clip = server.load::<AnimationClip>(&path.to_string())?;
                server.wait_ready(std::slice::from_ref(path), LOAD_TIMEOUT)?;
                Ok(server.get(clip).expect("a ready clip has a value"))
            })
            .collect::<Result<_, RigMakeError>>()?;
        Ok(Self { model, clips })
    }
}
