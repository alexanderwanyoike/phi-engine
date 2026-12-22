use std::fmt;

use phi_asset::{AssetKind, AssetPath, AssetPathError};
use thiserror::Error;

/// A WAV or Ogg file of `assets/` with no label, as a play takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundPath(AssetPath);

impl SoundPath {
    /// # Errors
    /// Gives an error for a path that is not an asset path, or not of a sound file.
    pub fn new(path: &str) -> Result<Self, SoundPathError> {
        let asset = AssetPath::new(path)?;
        if asset.kind()? != AssetKind::Sound || asset.label().is_some() {
            return Err(SoundPathError::NotSound(path.to_owned()));
        }
        Ok(Self(asset))
    }

    pub fn asset_path(&self) -> &AssetPath {
        &self.0
    }
}

impl fmt::Display for SoundPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SoundPathError {
    #[error(transparent)]
    Asset(#[from] AssetPathError),
    #[error("{0}: use a WAV or Ogg file path in assets/")]
    NotSound(String),
}
