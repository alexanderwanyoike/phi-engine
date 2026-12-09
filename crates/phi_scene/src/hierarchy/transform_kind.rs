use std::fmt;

#[derive(Debug, Clone, Copy)]
pub enum TransformKind {
    TwoD,
    ThreeD,
}

impl fmt::Display for TransformKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TwoD => "2D",
            Self::ThreeD => "3D",
        })
    }
}
