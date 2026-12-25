mod links;
mod reload;
mod revision;
mod views;
#[cfg(not(target_arch = "wasm32"))]
mod wait;

use std::any::TypeId;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{mpsc, Arc};

use crate::job::{self, Completion, DependencyJob, Job, Loader};
use crate::loader::AssetData;
use crate::{
    Asset, AssetError, AssetLoader, AssetPath, AssetPathError, Assets, FileReader, Handle,
    LoadContext, LoadState, MemoryReader, ReadError,
};

struct Entry {
    id: u32,
    kind: Option<TypeId>,
    state: LoadState,
    data: Option<(u32, AssetData)>,
    retry_error: Option<Box<AssetError>>,
}

impl Entry {
    fn begin_load(&mut self) {
        if let LoadState::Failed(error) = std::mem::replace(&mut self.state, LoadState::Loading) {
            self.retry_error = Some(Box::new(error));
        }
    }

    fn fail(&mut self, error: AssetError) {
        self.retry_error = None;
        self.state = LoadState::Failed(error);
    }

    fn load_error(&self) -> Option<&AssetError> {
        match &self.state {
            LoadState::Loading => self.retry_error.as_deref(),
            LoadState::Ready => None,
            LoadState::Failed(error) => Some(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetListing {
    pub path: AssetPath,
    pub state: LoadState,
}

/// One identity for every asset path, independent of the source of the bytes.
pub struct AssetServer {
    revision: u64,
    reader: Box<dyn FileReader>,
    entries: BTreeMap<AssetPath, Entry>,
    paths: Vec<AssetPath>,
    loaders: BTreeMap<String, Loader>,
    pending: BTreeMap<AssetPath, Job>,
    reads: BTreeSet<AssetPath>,
    dependencies: BTreeMap<AssetPath, BTreeSet<AssetPath>>,
    asset_links: BTreeMap<AssetPath, Vec<AssetPath>>,
    reload_after: BTreeSet<AssetPath>,
    held: BTreeSet<AssetPath>,
    warnings: BTreeSet<(AssetPath, String)>,
    send: mpsc::Sender<(AssetPath, Completion)>,
    receive: mpsc::Receiver<(AssetPath, Completion)>,
}

impl Default for AssetServer {
    fn default() -> Self {
        Self::new(MemoryReader::default())
    }
}

impl AssetServer {
    pub fn new(reader: impl FileReader) -> Self {
        let (send, receive) = mpsc::channel();
        Self {
            revision: revision::next(),
            reader: Box::new(reader),
            entries: BTreeMap::new(),
            paths: Vec::new(),
            loaders: BTreeMap::new(),
            pending: BTreeMap::new(),
            reads: BTreeSet::new(),
            dependencies: BTreeMap::new(),
            asset_links: BTreeMap::new(),
            reload_after: BTreeSet::new(),
            held: BTreeSet::new(),
            warnings: BTreeSet::new(),
            send,
            receive,
        }
    }

    pub fn add_loader(&mut self, loader: impl AssetLoader) {
        let loader: Loader = Arc::new(loader);
        for extension in loader.extensions() {
            self.loaders
                .insert(extension.to_ascii_lowercase(), loader.clone());
        }
    }

    pub fn load<T: Asset>(&mut self, path: &str) -> Result<Handle<T>, AssetPathError> {
        let path = AssetPath::new(path)?;
        let id = self.request(&path, Some(TypeId::of::<T>()))?;
        Ok(Handle::new(id))
    }

    fn request(&mut self, path: &AssetPath, kind: Option<TypeId>) -> Result<u32, AssetPathError> {
        path.kind()?;
        let file = path.without_label();
        let new_path = !self.entries.contains_key(path);
        let new_file = !self.entries.contains_key(&file);
        let id = self.ensure_entry(path, kind)?;
        if new_file {
            self.ensure_entry(&file, None)?;
            self.start(file);
        } else if new_path && !self.pending.contains_key(&file) {
            if let Some(LoadState::Failed(error)) = self.state(&file) {
                let error = error.clone();
                self.fail(path, error);
            } else {
                self.fail(path, self.unknown_label(path));
            }
        }
        Ok(id)
    }

    fn ensure_entry(
        &mut self,
        path: &AssetPath,
        kind: Option<TypeId>,
    ) -> Result<u32, AssetPathError> {
        if let Some(entry) = self.entries.get_mut(path) {
            if kind.is_some() && entry.kind.is_some() && entry.kind != kind {
                return Err(AssetPathError::WrongType(path.to_string()));
            }
            return Ok(entry.id);
        }
        let id = u32::try_from(self.paths.len()).map_err(|_| AssetPathError::NoFreeHandle)?;
        self.revision = revision::next();
        self.paths.push(path.clone());
        self.entries.insert(
            path.clone(),
            Entry {
                id,
                // Only decoded data determines the type of a path.
                kind: None,
                state: LoadState::Loading,
                data: None,
                retry_error: None,
            },
        );
        Ok(id)
    }

    pub fn path<T: Asset>(&self, handle: Handle<T>) -> Option<&AssetPath> {
        self.paths.get(handle.id() as usize)
    }

    /// Reports a type mismatch after the loader has found the type of the data.
    pub fn handle_state<T: Asset>(&self, handle: Handle<T>) -> Option<LoadState> {
        match self.handle_entry(handle)? {
            Ok(entry) => Some(entry.state.clone()),
            Err(error) => Some(LoadState::Failed(error)),
        }
    }

    /// The error of the last load of the handle, or a type mismatch. A load in retry after a
    /// failed load keeps the error until it is ready.
    pub fn load_error<T: Asset>(&self, handle: Handle<T>) -> Option<AssetError> {
        match self.handle_entry(handle)? {
            Ok(entry) => entry.load_error().cloned(),
            Err(error) => Some(error),
        }
    }

    /// The entry of the handle, or a `WrongType` error when the loader found another type.
    fn handle_entry<T: Asset>(&self, handle: Handle<T>) -> Option<Result<&Entry, AssetError>> {
        let path = self.path(handle)?;
        let entry = self.entries.get(path)?;
        if entry.kind.is_some_and(|kind| kind != TypeId::of::<T>()) {
            return Some(Err(AssetError::WrongType {
                path: path.to_string(),
            }));
        }
        Some(Ok(entry))
    }

    pub fn state(&self, path: &AssetPath) -> Option<&LoadState> {
        self.entries.get(path).map(|entry| &entry.state)
    }

    /// Gives the version of the ready value. A pending or failed load gives no version.
    pub fn ready_version(&self, path: &AssetPath) -> Option<u32> {
        let entry = self.entries.get(path)?;
        if entry.state == LoadState::Ready {
            entry.data.as_ref().map(|(version, _)| *version)
        } else {
            None
        }
    }

    /// The loaded value of one handle, with no copy of the other values as in `assets`.
    pub fn get<T: Asset>(&self, handle: Handle<T>) -> Option<Arc<T>> {
        let (_, data) = self.entries.get(self.path(handle)?)?.data.as_ref()?;
        Arc::downcast::<T>(data.clone()).ok()
    }

    pub fn assets<T: Asset>(&self) -> Assets<T> {
        let entries = self
            .entries
            .values()
            .filter_map(|entry| {
                let (version, data) = entry.data.as_ref()?;
                let data = Arc::downcast::<T>(data.clone()).ok()?;
                Some((Handle::new(entry.id), (*version, data)))
            })
            .collect();
        Assets { entries }
    }

    pub fn list(&self) -> Vec<AssetListing> {
        self.entries
            .iter()
            .map(|(path, entry)| AssetListing {
                path: path.clone(),
                state: entry.state.clone(),
            })
            .collect()
    }

    /// Each failed path and its error, including errors from loads now in retry.
    pub fn load_errors(&self) -> impl Iterator<Item = (&AssetPath, &AssetError)> {
        self.entries
            .iter()
            .filter_map(|(path, entry)| entry.load_error().map(|error| (path, error)))
    }

    pub fn is_holding(&self) -> bool {
        self.held
            .iter()
            .any(|path| matches!(self.state(path), Some(LoadState::Loading)))
    }

    fn start(&mut self, file: AssetPath) {
        self.revision = revision::next();
        let Some(loader) = self
            .loaders
            .get(&file.extension().to_ascii_lowercase())
            .cloned()
        else {
            let error = AssetError::NoLoader {
                path: file.to_string(),
            };
            self.fail_file(&file, error);
            return;
        };
        for (path, entry) in &mut self.entries {
            if path.file() == file.file() {
                entry.begin_load();
            }
        }
        self.pending.insert(file.clone(), Job::Reading(loader));
        self.start_read(&file);
    }

    fn start_read(&mut self, path: &AssetPath) {
        if self.reads.insert(path.clone()) {
            self.reader.start(path);
        }
    }

    fn run(
        &mut self,
        path: AssetPath,
        work: impl FnOnce(&AssetPath) -> Completion + Send + 'static,
    ) {
        let send = self.send.clone();
        let job_path = path.clone();
        let started = self.reader.run(Box::new(move || {
            let path = job_path;
            let result = work(&path);
            if send.send((path, result)).is_err() {
                tracing::debug!("the asset server stopped during a load");
            }
        }));
        if let Err(error) = started {
            let error = error.at(&path);
            self.pending.remove(&path);
            self.fail_file(&path, error);
        }
    }

    pub fn poll(&mut self) {
        let mut reads = self.reader.poll();
        reads.sort_by(|a, b| a.0.cmp(&b.0));
        let mut done = BTreeMap::new();
        for (path, result) in reads {
            self.reads.remove(&path);
            self.on_read(&path, result, &mut done);
        }
        loop {
            let completions: BTreeMap<_, _> = self.receive.try_iter().collect();
            if completions.is_empty() {
                break;
            }
            for (path, result) in completions {
                match result {
                    Completion::Dependencies(Ok(job)) => self.on_dependencies(path, job, &mut done),
                    Completion::Loaded(result) => {
                        done.insert(path, result);
                    }
                    Completion::Dependencies(Err(error)) => {
                        done.insert(path, Err(error));
                    }
                }
            }
        }
        for (path, result) in done {
            self.pending.remove(&path);
            match result {
                Ok(context) => self.apply(context),
                Err(error) => self.fail_file(&path, error),
            }
            if self.reload_after.remove(&path) {
                self.start(path);
            }
        }
        self.held.retain(|path| {
            self.entries
                .get(path)
                .is_some_and(|entry| entry.state == LoadState::Loading)
        });
    }

    fn on_read(
        &mut self,
        path: &AssetPath,
        mut result: Result<Vec<u8>, ReadError>,
        done: &mut BTreeMap<AssetPath, Result<LoadContext, AssetError>>,
    ) {
        let dependents: Vec<_> = self
            .pending
            .iter()
            .filter_map(|(file, job)| match job {
                Job::Waiting(job) if job.missing.contains(path) => Some(file.clone()),
                _ => None,
            })
            .collect();
        if matches!(self.pending.get(path), Some(Job::Reading(_))) {
            let Some(Job::Reading(loader)) = self.pending.remove(path) else {
                unreachable!()
            };
            match &mut result {
                Ok(bytes) => {
                    // A music file can be megabytes, and in the browser each copy here makes the
                    // wasm memory grow by the size of the file.
                    let bytes = if dependents.is_empty() {
                        std::mem::take(bytes)
                    } else {
                        bytes.clone()
                    };
                    self.pending.insert(path.clone(), Job::Discovering);
                    self.run(path.clone(), move |path| job::discover(loader, path, bytes));
                }
                Err(error) => {
                    done.insert(path.clone(), Err(error.clone().at(path)));
                }
            }
        }
        for file in dependents {
            let Some(Job::Waiting(mut job)) = self.pending.remove(&file) else {
                unreachable!()
            };
            match &result {
                Ok(bytes) => {
                    job.missing.remove(path);
                    job.received.insert(path.clone(), bytes.clone());
                    self.on_dependencies(file, job, done);
                }
                Err(error) => {
                    done.insert(file, Err(error.clone().at(path)));
                }
            }
        }
    }

    fn on_dependencies(
        &mut self,
        path: AssetPath,
        mut job: DependencyJob,
        done: &mut BTreeMap<AssetPath, Result<LoadContext, AssetError>>,
    ) {
        if let Some(links) = job.links.take() {
            match self.link_assets(&path, links) {
                Ok(assets) => job.linked_assets = assets,
                Err(error) => {
                    done.insert(path, Err(error));
                    return;
                }
            }
        }
        self.dependencies.insert(
            path.clone(),
            job.missing
                .iter()
                .chain(job.received.keys())
                .cloned()
                .collect(),
        );
        if job.missing.is_empty() {
            self.pending.insert(path.clone(), Job::Decoding);
            self.run(path, move |path| job::decode(path.clone(), job));
        } else {
            for dependency in &job.missing {
                self.start_read(dependency);
            }
            self.pending.insert(path, Job::Waiting(job));
        }
    }

    fn apply(&mut self, context: LoadContext) {
        self.revision = revision::next();
        let file = context.path;
        let mut parts = context.parts;
        for warning in context.warnings {
            if self.warnings.insert((file.clone(), warning.clone())) {
                tracing::warn!(path = %file, "{warning}");
            }
        }
        for path in parts.keys() {
            if let Err(error) = self.ensure_entry(path, None) {
                let error = AssetError::InvalidOutput {
                    path: path.to_string(),
                    cause: error.to_string(),
                };
                self.fail_file(&file, error);
                return;
            }
        }
        let known = parts
            .keys()
            .filter_map(|path| path.label())
            .collect::<Vec<_>>()
            .join(", ");
        let affected: Vec<_> = self
            .entries
            .keys()
            .filter(|path| path.file() == file.file())
            .cloned()
            .collect();
        for path in affected {
            if let Some(data) = parts.remove(&path) {
                let entry = self
                    .entries
                    .get_mut(&path)
                    .expect("all output paths have an entry");
                let kind = data.as_ref().type_id();
                if entry.kind.is_some_and(|previous| previous != kind) {
                    let error = AssetError::WrongType {
                        path: path.to_string(),
                    };
                    tracing::error!(%path, %error);
                    entry.fail(error);
                    continue;
                }
                entry.kind = Some(kind);
                let version = entry
                    .data
                    .as_ref()
                    .map_or(1, |(version, _)| version.saturating_add(1));
                entry.data = Some((version, data));
                entry.retry_error = None;
                entry.state = LoadState::Ready;
            } else {
                self.fail(&path, unknown_label_error(&path, known.clone()));
            }
        }
    }

    fn unknown_label(&self, path: &AssetPath) -> AssetError {
        let known = self
            .entries
            .iter()
            .filter(|(candidate, entry)| candidate.file() == path.file() && entry.data.is_some())
            .filter_map(|(candidate, _)| candidate.label())
            .collect::<Vec<_>>()
            .join(", ");
        unknown_label_error(path, known)
    }

    fn fail_file(&mut self, file: &AssetPath, error: AssetError) {
        self.revision = revision::next();
        tracing::error!(path = %file, %error);
        for (path, entry) in &mut self.entries {
            if path.file() == file.file() {
                entry.fail(error.clone());
            }
        }
    }

    fn fail(&mut self, path: &AssetPath, error: AssetError) {
        tracing::error!(%path, %error);
        if let Some(entry) = self.entries.get_mut(path) {
            entry.fail(error);
        }
    }
}

fn unknown_label_error(path: &AssetPath, known: String) -> AssetError {
    AssetError::UnknownLabel {
        path: path.to_string(),
        label: path.label().unwrap_or("(main asset)").to_owned(),
        known,
    }
}
