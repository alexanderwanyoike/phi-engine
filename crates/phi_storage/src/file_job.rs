use crate::file_key::FileKey;
use crate::settings_job::SettingsJob;
use crate::write_job::WriteJob;

/// One write for the thread of the writer.
#[derive(Debug)]
pub(crate) enum FileJob {
    Save(WriteJob),
    Settings(SettingsJob),
}

impl FileJob {
    pub(crate) fn key(&self) -> FileKey {
        match self {
            Self::Save(job) => FileKey::Save(job.id.clone()),
            Self::Settings(_) => FileKey::Settings,
        }
    }
}
