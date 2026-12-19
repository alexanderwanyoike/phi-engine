use crate::ScreenStage;

/// What a material file draws, from its `kind` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialKind {
    Mesh,
    Screen(ScreenStage),
    Sky,
}
