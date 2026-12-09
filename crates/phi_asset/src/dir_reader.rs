use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use crate::{AssetPath, FileReader, ReadError, ReadResult};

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

fn read_file(project: &Path, path: &AssetPath) -> Result<Vec<u8>, ReadError> {
    fn map_io(error: io::Error) -> ReadError {
        if error.kind() == io::ErrorKind::NotFound {
            ReadError::Missing
        } else {
            ReadError::Io(error.to_string())
        }
    }
    let assets = project.join("assets");
    let file: PathBuf = project
        .join(path.file().as_path())
        .canonicalize()
        .map_err(map_io)?;
    if !file.starts_with(assets) {
        return Err(ReadError::Io("the file is outside assets/".into()));
    }
    std::fs::read(file).map_err(map_io)
}
