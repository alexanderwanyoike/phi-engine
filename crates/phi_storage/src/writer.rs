use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use crate::file_end::FileEnd;
use crate::file_job::FileJob;
use crate::file_key::FileKey;
use crate::safe_write::write_save;
use crate::save_folder::SaveFolder;
use crate::settings_folder::SettingsFolder;
use crate::settings_job::SettingsJob;
use crate::settings_write::write_settings;
use crate::slot_id::SlotId;
use crate::write_end::WriteEnd;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// The window does not react while the game waits for its last saves. After this time, a player
/// can think that the game has a fault.
const LONG_WAIT: Duration = Duration::from_secs(5);

/// Writes the saves and the settings in a thread, because a sync to the disk can take longer than
/// a frame.
///
/// Each slot, and also the settings file, has at most one write in progress and one save that
/// waits. A newer save replaces the one that waits.
#[derive(Debug)]
pub(crate) struct Writer {
    folder: SaveFolder,
    settings: SettingsFolder,
    /// The thread starts with the first save.
    thread: Option<WriterThread>,
    /// The slots whose files the store read or wrote. A file of a different slot is not known, so
    /// nothing must replace it.
    known: BTreeSet<SlotId>,
    /// True after the first save of the settings in this run. The file has the values of the
    /// game from then on.
    has_saved_settings: bool,
    in_progress: BTreeSet<FileKey>,
    waiting: BTreeMap<FileKey, FileJob>,
}

#[derive(Debug)]
struct WriterThread {
    /// Each write. The flag tells if the slot of a save is known.
    jobs: Sender<(FileJob, bool)>,
    progress: Receiver<FileEnd>,
}

impl Writer {
    pub(crate) fn new(
        folder: SaveFolder,
        settings: SettingsFolder,
        known: BTreeSet<SlotId>,
    ) -> Self {
        Self {
            folder,
            settings,
            thread: None,
            known,
            has_saved_settings: false,
            in_progress: BTreeSet::new(),
            waiting: BTreeMap::new(),
        }
    }

    pub(crate) fn knows(&self, id: &SlotId) -> bool {
        self.known.contains(id)
    }

    pub(crate) fn forget(&mut self, id: &SlotId) {
        self.known.remove(id);
    }

    pub(crate) fn write(&mut self, job: WriteJob) -> WriteState {
        self.add(FileJob::Save(job))
    }

    pub(crate) fn write_settings(&mut self, job: SettingsJob) -> WriteState {
        self.add(FileJob::Settings(job))
    }

    fn add(&mut self, job: FileJob) -> WriteState {
        let key = job.key();
        if self.in_progress.contains(&key) {
            self.waiting.insert(key, job);
            return WriteState::Saving;
        }
        self.send(job)
    }

    /// The writes that ended since the last call.
    pub(crate) fn poll(&mut self) -> Vec<FileEnd> {
        let mut progress = Vec::new();
        while let Some(thread) = &self.thread {
            match thread.progress.try_recv() {
                Ok(end) => progress.push(self.after(end)),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => progress.extend(self.thread_stopped()),
            }
        }
        progress
    }

    /// Waits until each write has ended.
    pub(crate) fn finish(&mut self) -> Vec<FileEnd> {
        self.finish_and_warn_after(LONG_WAIT)
    }

    fn finish_and_warn_after(&mut self, limit: Duration) -> Vec<FileEnd> {
        let warn_at = Instant::now() + limit;
        let mut progress = Vec::new();
        while !self.in_progress.is_empty() {
            let Some(thread) = &self.thread else { break };
            let wait = warn_at.saturating_duration_since(Instant::now());
            match thread.progress.recv_timeout(wait) {
                Ok(end) => progress.push(self.after(end)),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    let files: Vec<_> = self.in_progress.iter().map(ToString::to_string).collect();
                    tracing::warn!(
                        files = files.join(", "),
                        "The disk is slow. The game waits for its last saves before it closes"
                    );
                    break;
                }
            }
        }
        progress.extend(self.wait_while(|writer| !writer.in_progress.is_empty()));
        progress
    }

    /// Waits until the slot has no write. It does not start the save that waits, but returns it.
    pub(crate) fn stop_slot(&mut self, id: &SlotId) -> (Vec<FileEnd>, Option<WriteJob>) {
        let key = FileKey::Save(id.clone());
        let waiting = match self.waiting.remove(&key) {
            Some(FileJob::Save(job)) => Some(job),
            _ => None,
        };
        let progress = self.wait_while(|writer| writer.in_progress.contains(&key));
        (progress, waiting)
    }

    fn wait_while(&mut self, is_busy: impl Fn(&Self) -> bool) -> Vec<FileEnd> {
        let mut progress = Vec::new();
        while is_busy(self) {
            match self.thread.as_ref().map(|thread| thread.progress.recv()) {
                Some(Ok(end)) => progress.push(self.after(end)),
                Some(Err(_)) | None => progress.extend(self.thread_stopped()),
            }
        }
        progress
    }

    /// Starts the save that waits for the end of this write.
    fn after(&mut self, end: FileEnd) -> FileEnd {
        match end {
            FileEnd::Save(end) => FileEnd::Save(self.after_save(end)),
            FileEnd::Settings(state) => {
                self.in_progress.remove(&FileKey::Settings);
                self.has_saved_settings |= state == WriteState::Saved;
                let next = self.waiting.remove(&FileKey::Settings);
                FileEnd::Settings(next.map_or(state, |job| self.send(job)))
            }
        }
    }

    fn after_save(&mut self, mut end: WriteEnd) -> WriteEnd {
        let key = FileKey::Save(end.id.clone());
        self.in_progress.remove(&key);
        if end.state == WriteState::Saved {
            self.known.insert(end.id.clone());
        }
        if let Some(FileJob::Save(mut job)) = self.waiting.remove(&key) {
            end.remove_replaced(&mut job.refused);
            end.state = self.send(FileJob::Save(job));
        }
        end
    }

    fn send(&mut self, mut job: FileJob) -> WriteState {
        let key = job.key();
        let is_known = matches!(&job, FileJob::Save(job) if self.knows(&job.id));
        if let FileJob::Settings(job) = &mut job {
            if self.has_saved_settings {
                job.start_fault = None;
            }
        }
        let sent = self
            .running_thread()
            .and_then(|thread| thread.jobs.send((job, is_known)).map_err(io::Error::other));
        match sent {
            Ok(()) => {
                self.in_progress.insert(key);
                WriteState::Saving
            }
            Err(error) => {
                tracing::error!(%error, "Cannot start the writer of the save files");
                WriteState::writer_stopped()
            }
        }
    }

    fn running_thread(&mut self) -> io::Result<&WriterThread> {
        let thread = match self.thread.take() {
            Some(thread) => thread,
            None => WriterThread::start(self.folder.clone(), self.settings.clone())?,
        };
        Ok(self.thread.insert(thread))
    }

    /// The writes that a thread with a fault did not end.
    fn thread_stopped(&mut self) -> Vec<FileEnd> {
        self.thread = None;
        self.waiting.clear();
        std::mem::take(&mut self.in_progress)
            .into_iter()
            .map(|key| match key {
                FileKey::Save(id) => FileEnd::Save(WriteEnd::stopped(id)),
                FileKey::Settings => FileEnd::Settings(WriteState::writer_stopped()),
            })
            .collect()
    }
}

impl WriterThread {
    fn start(folder: SaveFolder, settings: SettingsFolder) -> io::Result<Self> {
        let (jobs, queue) = channel::<(FileJob, bool)>();
        let (ends, progress) = channel();
        thread::Builder::new()
            .name("phi-saves".to_owned())
            .spawn(move || {
                for (job, is_known) in queue {
                    let end = match job {
                        FileJob::Save(job) => FileEnd::Save(write_save(&folder, job, is_known)),
                        FileJob::Settings(job) => {
                            FileEnd::Settings(write_settings(&settings, &job))
                        }
                    };
                    // A store that is gone reads no result, but its saves must reach the disk.
                    let _ = ends.send(end);
                }
            })?;
        Ok(Self { jobs, progress })
    }
}

#[cfg(all(test, unix))]
mod tests;
