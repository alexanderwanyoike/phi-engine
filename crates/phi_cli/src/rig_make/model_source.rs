use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use phi_engine::asset::{Asset, AssetPath, AssetServer, DirReader};
use phi_engine::scene::{AnimationClip, GltfLoader, Mesh, Model, Skin};

use super::error::RigMakeError;

const LOAD_TIMEOUT: Duration = Duration::from_secs(30);

/// A model with its clips and its skinned meshes, read by the glTF loader of the engine.
pub(super) struct ModelSource {
    pub model: Arc<Model>,
    pub clips: Vec<Arc<AnimationClip>>,
    pub skinned: Vec<(Arc<Mesh>, Arc<Skin>)>,
}

impl ModelSource {
    pub fn load(project: &Path, file: &str) -> Result<Self, RigMakeError> {
        let reader = DirReader::new(project).map_err(|source| RigMakeError::Io {
            path: project.to_owned(),
            source,
        })?;
        let mut server = AssetServer::new(reader);
        server.add_loader(GltfLoader);
        let model = load::<Model>(&mut server, &AssetPath::new(file)?)?;
        let clips = model
            .clips
            .iter()
            .map(|(_, path)| load(&mut server, path))
            .collect::<Result<_, _>>()?;
        let mut skinned = Vec::new();
        for node in model.nodes() {
            let Some(skin) = node.skin else {
                continue;
            };
            let skin = load::<Skin>(&mut server, &model.skins[skin])?;
            for primitive in &node.primitives {
                skinned.push((load(&mut server, &primitive.mesh)?, skin.clone()));
            }
        }
        Ok(Self {
            model,
            clips,
            skinned,
        })
    }
}

fn load<T: Asset>(server: &mut AssetServer, path: &AssetPath) -> Result<Arc<T>, RigMakeError> {
    let handle = server.load::<T>(&path.to_string())?;
    server.wait_ready(std::slice::from_ref(path), LOAD_TIMEOUT)?;
    Ok(server.get(handle).expect("a ready asset has a value"))
}
