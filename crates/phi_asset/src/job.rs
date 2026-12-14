use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::{AssetError, AssetLoader, AssetPath, DependencyBytes, LoadContext};

pub(crate) type Loader = Arc<dyn AssetLoader>;

pub(crate) enum Job {
    Reading(Loader),
    Discovering,
    Waiting(DependencyJob),
    Decoding,
}

pub(crate) struct DependencyJob {
    pub loader: Loader,
    pub bytes: Vec<u8>,
    pub missing: BTreeSet<AssetPath>,
    pub received: DependencyBytes,
    pub links: Option<Vec<AssetPath>>,
    pub linked_assets: BTreeMap<AssetPath, u32>,
}

pub(crate) enum Completion {
    Dependencies(Result<DependencyJob, AssetError>),
    Loaded(Result<LoadContext, AssetError>),
}

pub(crate) fn discover(loader: Loader, path: &AssetPath, bytes: Vec<u8>) -> Completion {
    Completion::Dependencies(loader.discover_dependencies(&bytes, path).map(|paths| {
        DependencyJob {
            loader,
            bytes,
            missing: paths
                .bytes
                .into_iter()
                .map(|path| path.without_label())
                .collect(),
            received: BTreeMap::new(),
            links: Some(paths.links),
            linked_assets: BTreeMap::new(),
        }
    }))
}

pub(crate) fn decode(path: AssetPath, job: DependencyJob) -> Completion {
    let mut context = LoadContext::new(path, job.linked_assets);
    Completion::Loaded(
        job.loader
            .load(&job.bytes, &job.received, &mut context)
            .map(|()| context),
    )
}
