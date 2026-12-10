use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use crate::{AssetError, AssetPath, FileReader, ReadError, ReadResult};

enum Work {
    Read(AssetPath),
    Decode(Box<dyn FnOnce() + Send>),
}

enum Output {
    Read(ReadResult),
    Decoded,
}

/// One worker reads files and decodes assets without blocking game frames.
pub struct DirReader {
    send: mpsc::Sender<Work>,
    receive: mpsc::Receiver<Output>,
    ready: Vec<ReadResult>,
    worker: std::thread::JoinHandle<()>,
}

impl DirReader {
    pub fn new(project_dir: &Path) -> io::Result<Self> {
        let project_dir = project_dir.canonicalize()?;
        let (send, jobs) = mpsc::channel();
        let (results, receive) = mpsc::channel();
        let worker = std::thread::Builder::new()
            .name("phi-assets".into())
            .spawn(move || {
                while let Ok(job) = jobs.recv() {
                    let output = match job {
                        Work::Read(path) => {
                            let result = read_file(&project_dir, &path);
                            Output::Read((path, result))
                        }
                        Work::Decode(job) => {
                            job();
                            Output::Decoded
                        }
                    };
                    if results.send(output).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            send,
            receive,
            ready: Vec::new(),
            worker,
        })
    }

    fn save_result(&mut self, result: Output) {
        if let Output::Read(read) = result {
            self.ready.push(read);
        }
    }
}

impl FileReader for DirReader {
    fn start(&mut self, path: &AssetPath) {
        if self.send.send(Work::Read(path.clone())).is_err() {
            self.ready.push((
                path.clone(),
                Err(ReadError::Io("the file worker stopped".into())),
            ));
        }
    }

    fn poll(&mut self) -> Vec<ReadResult> {
        while let Ok(result) = self.receive.try_recv() {
            self.save_result(result);
        }
        std::mem::take(&mut self.ready)
    }

    fn run(&mut self, job: Box<dyn FnOnce() + Send>) -> Result<(), ReadError> {
        self.send
            .send(Work::Decode(job))
            .map_err(|_| ReadError::Io("the file worker stopped".into()))
    }

    fn wait(&mut self, timeout: Duration) {
        if let Ok(result) = self.receive.recv_timeout(timeout) {
            self.save_result(result);
        }
    }
}

impl std::fmt::Debug for DirReader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DirReader")
            .field("worker", &self.worker.thread().id())
            .finish_non_exhaustive()
    }
}

/// Reads a normal file in a project's assets folder without a game.
/// # Errors
/// Returns an error if the asset is missing, outside assets/ or cannot be read.
pub fn read_project_asset(project: &Path, path: &AssetPath) -> Result<Vec<u8>, AssetError> {
    let project = project
        .canonicalize()
        .map_err(|error| map_io(error).at(path))?;
    read_file(&project, path).map_err(|error| error.at(path))
}

/// Reads an asset path relative to a supplied asset folder, for a standalone model file.
/// # Errors
/// Returns an error if the file is missing, outside the folder or cannot be read.
pub fn read_folder_asset(folder: &Path, path: &AssetPath) -> Result<Vec<u8>, AssetError> {
    let folder = folder
        .canonicalize()
        .map_err(|error| map_io(error).at(path))?;
    read_in_folder(&folder, path).map_err(|error| error.at(path))
}

fn map_io(error: io::Error) -> ReadError {
    if error.kind() == io::ErrorKind::NotFound {
        ReadError::Missing
    } else {
        ReadError::Io(error.to_string())
    }
}

fn read_file(project: &Path, path: &AssetPath) -> Result<Vec<u8>, ReadError> {
    let assets = project.join("assets");
    let canonical = assets.canonicalize().map_err(map_io)?;
    if canonical != assets {
        return Err(ReadError::Io("assets must be a project directory".into()));
    }
    read_in_folder(&assets, path)
}

fn read_in_folder(folder: &Path, path: &AssetPath) -> Result<Vec<u8>, ReadError> {
    let relative = path
        .file()
        .as_str()
        .strip_prefix("assets/")
        .expect("an AssetPath starts in assets/");
    let file: PathBuf = folder.join(relative).canonicalize().map_err(map_io)?;
    if !file.starts_with(folder) {
        return Err(ReadError::Io("the file is outside the asset folder".into()));
    }
    // Check the opened file and do not wait on a special file, as for scene reads.
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NONBLOCK);
    let mut open = options.open(file).map_err(map_io)?;
    if !open.metadata().map_err(map_io)?.is_file() {
        return Err(ReadError::Io("the asset is not a normal file".into()));
    }
    let mut bytes = Vec::new();
    open.read_to_end(&mut bytes).map_err(map_io)?;
    Ok(bytes)
}
