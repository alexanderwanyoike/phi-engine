use phi_asset::{AssetPath, AssetPathError};
use phi_scene::{TextureFileLink, TextureLinkError};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WireTextureLink {
    Link(TextureFileLink<String>),
    // A wrong link must fail its command, not the other commands of the step.
    Invalid(Value),
}

impl WireTextureLink {
    pub(crate) fn from_file<P: AsRef<AssetPath>>(link: TextureFileLink<P>) -> Self {
        Self::Link(match link {
            TextureFileLink::Image(path) => TextureFileLink::Image(path.as_ref().to_string()),
            TextureFileLink::Render(name) => TextureFileLink::Render(name),
        })
    }

    pub(crate) fn into_file<P>(self) -> Result<TextureFileLink<P>, TextureLinkError>
    where
        P: for<'a> TryFrom<&'a str, Error = AssetPathError> + AsRef<AssetPath>,
    {
        match self {
            Self::Link(TextureFileLink::Image(path)) => {
                let checked = P::try_from(path.as_str())?;
                if checked.as_ref().to_string() != path {
                    return Err(AssetPathError::Invalid(path).into());
                }
                Ok(TextureFileLink::Image(checked))
            }
            Self::Link(TextureFileLink::Render(name)) => Ok(TextureFileLink::Render(name)),
            Self::Invalid(value) => Err(TextureLinkError::InvalidValue(value.to_string())),
        }
    }
}
