use std::fmt;

use thiserror::Error;

use crate::ProjectPath;

/// The format selects the crate that provides the loader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetKind {
    Model,
    Image,
    Sound,
    Shader,
    Material,
    Effect,
    CubeMap,
}

/// A project file with an optional labelled part.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AssetPath {
    file: ProjectPath,
    label: Option<String>,
}

impl AssetPath {
    /// Accepts only asset files and their labelled parts.
    pub fn new(path: &str) -> Result<Self, AssetPathError> {
        let (file, label) = match path.split_once('#') {
            Some((file, label)) if !label.is_empty() && !label.contains('#') => {
                (file, Some(label.to_owned()))
            }
            Some(_) => return Err(AssetPathError::Invalid(path.to_owned())),
            None => (path, None),
        };
        if file.contains(['\\', ':', '\0']) {
            return Err(AssetPathError::Invalid(path.to_owned()));
        }
        let file = ProjectPath::new(file).map_err(|_| AssetPathError::Invalid(path.to_owned()))?;
        if !file.as_str().starts_with("assets/") {
            return Err(AssetPathError::Invalid(path.to_owned()));
        }
        Ok(Self { file, label })
    }

    pub fn file(&self) -> &ProjectPath {
        &self.file
    }

    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub fn extension(&self) -> &str {
        self.file
            .as_path()
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
    }

    pub fn kind(&self) -> Result<AssetKind, AssetPathError> {
        match self.extension().to_ascii_lowercase().as_str() {
            "glb" | "gltf" => Ok(AssetKind::Model),
            "png" | "jpg" | "jpeg" => Ok(AssetKind::Image),
            "wav" | "ogg" => Ok(AssetKind::Sound),
            "wesl" => Ok(AssetKind::Shader),
            "mat" => Ok(AssetKind::Material),
            "vfx" => Ok(AssetKind::Effect),
            "ktx2" => Ok(AssetKind::CubeMap),
            _ => Err(AssetPathError::UnknownExtension(self.to_string())),
        }
    }

    pub fn without_label(&self) -> Self {
        Self {
            file: self.file.clone(),
            label: None,
        }
    }

    pub fn with_label(&self, label: &str) -> Result<Self, AssetPathError> {
        Self::new(&format!("{}#{label}", self.file.as_str()))
    }
}

impl fmt::Display for AssetPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.file.as_str())?;
        if let Some(label) = &self.label {
            write!(f, "#{label}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AssetPathError {
    #[error("{0}: use a relative path in assets/ with an optional label")]
    Invalid(String),
    #[error(
        "{0}: Phi supports .glb, .gltf, .png, .jpg, .jpeg, .wav, .ogg, .wesl, .mat and .vfx files"
    )]
    UnknownExtension(String),
    #[error("{0}: the asset has a different type")]
    WrongType(String),
    #[error("the asset store has no free handles")]
    NoFreeHandle,
}
