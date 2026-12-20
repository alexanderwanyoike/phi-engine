use crate::ScreenStage;

/// What a material file draws, from its `kind` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialKind {
    Mesh,
    Screen(ScreenStage),
    Sky,
}

impl std::fmt::Display for MaterialKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Mesh => "mesh",
            Self::Screen(_) => "screen",
            Self::Sky => "sky",
        })
    }
}
