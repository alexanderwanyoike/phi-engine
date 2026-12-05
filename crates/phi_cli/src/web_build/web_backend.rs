/// The two GPU builds of the browser engine.
#[derive(Debug, Clone, Copy)]
pub(super) enum WebBackend {
    Standard,
    Full,
}

impl WebBackend {
    pub(super) const ALL: [Self; 2] = [Self::Standard, Self::Full];

    pub(super) fn feature(self) -> &'static str {
        match self {
            Self::Standard => "webgl",
            Self::Full => "webgpu",
        }
    }

    pub(super) fn folder(self) -> &'static str {
        match self {
            Self::Standard => "",
            Self::Full => "full",
        }
    }
}
