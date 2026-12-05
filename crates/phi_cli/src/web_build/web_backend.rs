use super::engine_files::{
    BASIC_BINDINGS_FILE, BASIC_ENGINE_FILE, BINDINGS_FILE, ENGINE_FILE, FULL_BINDINGS_FILE,
    FULL_ENGINE_FILE,
};

/// The independent builds of the browser engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WebBackend {
    Standard,
    Full,
    Basic,
}

impl WebBackend {
    pub(super) const ALL: [Self; 3] = [Self::Standard, Self::Full, Self::Basic];

    pub(super) fn feature(self) -> &'static str {
        match self {
            Self::Standard => "webgl",
            Self::Full => "webgpu",
            Self::Basic => "basic",
        }
    }

    pub(super) fn files(self) -> [&'static str; 2] {
        match self {
            Self::Standard => [ENGINE_FILE, BINDINGS_FILE],
            Self::Full => [FULL_ENGINE_FILE, FULL_BINDINGS_FILE],
            Self::Basic => [BASIC_ENGINE_FILE, BASIC_BINDINGS_FILE],
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Full => "Full",
            Self::Basic => "Basic",
        }
    }

    pub(super) fn folder(self) -> &'static str {
        match self {
            Self::Standard => "",
            Self::Full => "full",
            Self::Basic => "basic",
        }
    }
}
