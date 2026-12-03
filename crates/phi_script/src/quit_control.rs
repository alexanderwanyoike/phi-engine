/// The resource that lets the scripts close the game. A desktop window can close, so its host
/// allows it. A page or a headless run cannot, so there `Game.canQuit` is false.
#[derive(Debug, Default, Clone, Copy)]
pub struct QuitControl {
    can_quit: bool,
    requested: bool,
}

impl QuitControl {
    /// The control of a host that can close the game.
    pub fn allowed() -> Self {
        Self {
            can_quit: true,
            requested: false,
        }
    }

    pub fn can_quit(&self) -> bool {
        self.can_quit
    }

    /// Asks the host to close the game. A host that cannot close it ignores the request.
    pub fn request(&mut self) {
        if self.can_quit {
            self.requested = true;
        } else {
            tracing::warn!("Game.quit() does nothing here, because Game.canQuit is false");
        }
    }

    /// The scripts asked to close the game.
    pub fn is_requested(&self) -> bool {
        self.requested
    }
}
