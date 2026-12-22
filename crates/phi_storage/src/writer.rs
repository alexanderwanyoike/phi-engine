use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use crate::safe_write::write_save;
use crate::save_folder::SaveFolder;
use crate::slot_id::SlotId;
use crate::write_end::WriteEnd;
use crate::write_job::WriteJob;
use crate::write_state::WriteState;

/// The window does not react while the game waits for its last saves. After this time, a player
/// can think that the game has a fault.
const LONG_WAIT: Duration = Duration::from_secs(5);

/// Writes the saves in a thread, because a sync to the disk can take longer than a frame.
///
/// Each slot has at most one write in progress and one save that waits. A newer save replaces
/// the one that waits.
#[derive(Debug)]
pub(crate) struct Writer {
    folder: SaveFolder,
    /// The thread starts with the first save.
    thread: Option<WriterThread>,
    /// The slots whose files the store read or wrote. A file of a different slot is not known, so
    /// nothing must replace it.
    known: BTreeSet<SlotId>,
    in_progress: BTreeSet<SlotId>,
    waiting: BTreeMap<SlotId, WriteJob>,
}

#[derive(Debug)]
struct WriterThread {
    /// Each save, and whether its slot is known.
    jobs: Sender<(WriteJob, bool)>,
    progress: Receiver<WriteEnd>,
}

impl Writer {
    pub(crate) fn new(folder: SaveFolder, known: BTreeSet<SlotId>) -> Self {
        Self {
            folder,
            thread: None,
            known,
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
        if self.in_progress.contains(&job.id) {
            self.waiting.insert(job.id.clone(), job);
            return WriteState::Saving;
        }
        self.send(job)
    }

    /// The writes that ended since the last call.
    pub(crate) fn poll(&mut self) -> Vec<WriteEnd> {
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
    pub(crate) fn finish(&mut self) -> Vec<WriteEnd> {
        self.finish_and_warn_after(LONG_WAIT)
    }

    fn finish_and_warn_after(&mut self, limit: Duration) -> Vec<WriteEnd> {
        let warn_at = Instant::now() + limit;
        let mut progress = Vec::new();
        while !self.in_progress.is_empty() {
            let Some(thread) = &self.thread else { break };
            let wait = warn_at.saturating_duration_since(Instant::now());
            match thread.progress.recv_timeout(wait) {
                Ok(end) => progress.push(self.after(end)),
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    let slots: Vec<_> = self.in_progress.iter().map(ToString::to_string).collect();
                    tracing::warn!(
                        slots = slots.join(", "),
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
    pub(crate) fn stop_slot(&mut self, id: &SlotId) -> (Vec<WriteEnd>, Option<WriteJob>) {
        let waiting = self.waiting.remove(id);
        let progress = self.wait_while(|writer| writer.in_progress.contains(id));
        (progress, waiting)
    }

    fn wait_while(&mut self, is_busy: impl Fn(&Self) -> bool) -> Vec<WriteEnd> {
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
    fn after(&mut self, mut end: WriteEnd) -> WriteEnd {
        self.in_progress.remove(&end.id);
        if end.state == WriteState::Saved {
            self.known.insert(end.id.clone());
        }
        if let Some(mut job) = self.waiting.remove(&end.id) {
            end.remove_replaced(&mut job.refused);
            end.state = self.send(job);
        }
        end
    }

    fn send(&mut self, job: WriteJob) -> WriteState {
        let id = job.id.clone();
        let is_known = self.knows(&id);
        let sent = self
            .running_thread()
            .and_then(|thread| thread.jobs.send((job, is_known)).map_err(io::Error::other));
        match sent {
            Ok(()) => {
                self.in_progress.insert(id);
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
            None => WriterThread::start(self.folder.clone())?,
        };
        Ok(self.thread.insert(thread))
    }

    /// The writes that a thread with a fault did not end.
    fn thread_stopped(&mut self) -> Vec<WriteEnd> {
        self.thread = None;
        self.waiting.clear();
        std::mem::take(&mut self.in_progress)
            .into_iter()
            .map(WriteEnd::stopped)
            .collect()
    }
}

impl WriterThread {
    fn start(folder: SaveFolder) -> io::Result<Self> {
        let (jobs, queue) = channel::<(WriteJob, bool)>();
        let (ends, progress) = channel();
        thread::Builder::new()
            .name("phi-saves".to_owned())
            .spawn(move || {
                for (job, is_known) in queue {
                    let end = write_save(&folder, job, is_known);
                    // A store that is gone reads no result, but its saves must reach the disk.
                    let _ = ends.send(end);
                }
            })?;
        Ok(Self { jobs, progress })
    }
}

#[cfg(all(test, unix))]
mod tests;
