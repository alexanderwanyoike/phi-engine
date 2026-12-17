use phi_core::World;

use crate::browser_host::BrowserHost;
use crate::{ScriptError, ScriptSource};

/// The scripts that the page loaded before the game started. They load once.
pub(crate) struct PageScripts {
    has_loaded: bool,
}

impl PageScripts {
    pub(crate) const RELOADS: bool = false;

    pub(crate) fn new(source: ScriptSource) -> Self {
        match source {
            ScriptSource::Page => Self { has_loaded: false },
        }
    }

    /// Gives a host for the scripts on the first call, and nothing after it.
    pub(crate) fn new_host(&mut self, _world: &World) -> Option<Result<BrowserHost, ScriptError>> {
        if self.has_loaded {
            return None;
        }
        self.has_loaded = true;
        Some(BrowserHost::new())
    }
}
