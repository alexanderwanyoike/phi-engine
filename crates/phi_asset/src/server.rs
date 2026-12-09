mod views;

use std::any::TypeId;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{mpsc, Arc};

use crate::job::{self, Completion, DependencyJob, Job, Loader};
use crate::loader::AssetData;
use crate::{
    Asset, AssetError, AssetLoader, AssetPath, AssetPathError, Assets, FileReader, Handle,
    LoadContext, LoadState, MemoryReader, ProjectPath, ReadError,
};

struct Entry {
    id: u32,
    kind: Option<TypeId>,
    state: LoadState,
    data: Option<(u32, AssetData)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetListing {
    pub path: AssetPath,
    pub state: LoadState,
}

/// One identity for every asset path, independent of the source of the bytes.
pub struct AssetServer {
    reader: Box<dyn FileReader>,
    entries: BTreeMap<AssetPath, Entry>,
    paths: Vec<AssetPath>,
    loaders: BTreeMap<String, Loader>,
    pending: BTreeMap<AssetPath, Job>,
    reads: BTreeSet<AssetPath>,
    dependencies: BTreeMap<AssetPath, BTreeSet<AssetPath>>,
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
            reader: Box::new(reader),
            entries: BTreeMap::new(),
            paths: Vec::new(),
            loaders: BTreeMap::new(),
            pending: BTreeMap::new(),
            reads: BTreeSet::new(),
            dependencies: BTreeMap::new(),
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
        self.paths.push(path.clone());
        self.entries.insert(
            path.clone(),
            Entry {
                id,
                // Only decoded data determines the type of a path.
                kind: None,
                state: LoadState::Loading,
                data: None,
            },
        );
        Ok(id)
    }

    pub fn path<T: Asset>(&self, handle: Handle<T>) -> Option<&AssetPath> {
        self.paths.get(handle.id() as usize)
    }

    /// Reports a type mismatch after the loader has found the type of the data.
    pub fn handle_state<T: Asset>(&self, handle: Handle<T>) -> Option<LoadState> {
        let path = self.path(handle)?;
        let entry = self.entries.get(path)?;
        if entry.kind.is_some_and(|kind| kind != TypeId::of::<T>()) {
            return Some(LoadState::Failed(AssetError::WrongType {
                path: path.to_string(),
            }));
        }
        Some(entry.state.clone())
    }

    pub fn state(&self, path: &AssetPath) -> Option<&LoadState> {
        self.entries.get(path).map(|entry| &entry.state)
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

    pub fn hold(&mut self, paths: impl IntoIterator<Item = AssetPath>) {
        for path in paths {
            match self.request(&path, None) {
                Ok(_) => {
                    self.held.insert(path);
                }
                Err(error) => tracing::error!(%path, %error),
            }
        }
    }

    pub fn is_holding(&self) -> bool {
        self.held
            .iter()
            .any(|path| matches!(self.state(path), Some(LoadState::Loading)))
    }

    pub fn reload(&mut self, file: &ProjectPath) {
        self.reload_changed([file]);
    }

    /// Reloads each affected source once for a batch of file or folder changes.
    pub fn reload_changed<'a>(&mut self, files: impl IntoIterator<Item = &'a ProjectPath>) {
        let files: Vec<_> = files.into_iter().collect();
        let changed = |path: &ProjectPath| {
            files
                .iter()
                .any(|file| path.as_path().starts_with(file.as_path()))
        };
        let affected = self
            .dependencies
            .iter()
            .filter(|(path, deps)| {
                changed(path.file()) || deps.iter().any(|dep| changed(dep.file()))
            })
            .map(|(path, _)| path.clone());
        let direct = self
            .entries
            .keys()
            .filter(|path| path.label().is_none() && changed(path.file()))
            .cloned();
        let paths: BTreeSet<_> = affected.chain(direct).collect();
        for path in paths {
            if self.pending.contains_key(&path) {
                self.reload_after.insert(path);
            } else {
                self.start(path);
            }
        }
    }

    fn start(&mut self, file: AssetPath) {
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
                entry.state = LoadState::Loading;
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
                    Completion::Dependencies(Ok(job)) => self.on_dependencies(path, job),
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
        result: Result<Vec<u8>, ReadError>,
        done: &mut BTreeMap<AssetPath, Result<LoadContext, AssetError>>,
    ) {
        if matches!(self.pending.get(path), Some(Job::Reading(_))) {
            let Some(Job::Reading(loader)) = self.pending.remove(path) else {
                unreachable!()
            };
            match &result {
                Ok(bytes) => {
                    let bytes = bytes.clone();
                    self.pending.insert(path.clone(), Job::Discovering);
                    self.run(path.clone(), move |path| job::discover(loader, path, bytes));
                }
                Err(error) => {
                    done.insert(path.clone(), Err(error.clone().at(path)));
                }
            }
        }
        let dependents: Vec<_> = self
            .pending
            .iter()
            .filter_map(|(file, job)| match job {
                Job::Waiting(job) if job.missing.contains(path) => Some(file.clone()),
                _ => None,
            })
            .collect();
        for file in dependents {
            let Some(Job::Waiting(mut job)) = self.pending.remove(&file) else {
                unreachable!()
            };
            match &result {
                Ok(bytes) => {
                    job.missing.remove(path);
                    job.received.insert(path.clone(), bytes.clone());
                    self.on_dependencies(file, job);
                }
                Err(error) => {
                    done.insert(file, Err(error.clone().at(path)));
                }
            }
        }
    }

    fn on_dependencies(&mut self, path: AssetPath, job: DependencyJob) {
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
                    entry.state = LoadState::Failed(error);
                    continue;
                }
                entry.kind = Some(kind);
                let version = entry
                    .data
                    .as_ref()
                    .map_or(1, |(version, _)| version.saturating_add(1));
                entry.data = Some((version, data));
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
        tracing::error!(path = %file, %error);
        for (path, entry) in &mut self.entries {
            if path.file() == file.file() {
                entry.state = LoadState::Failed(error.clone());
            }
        }
    }

    fn fail(&mut self, path: &AssetPath, error: AssetError) {
        tracing::error!(%path, %error);
        if let Some(entry) = self.entries.get_mut(path) {
            entry.state = LoadState::Failed(error);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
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

fn unknown_label_error(path: &AssetPath, known: String) -> AssetError {
    AssetError::UnknownLabel {
        path: path.to_string(),
        label: path.label().unwrap_or("(main asset)").to_owned(),
        known,
    }
}
