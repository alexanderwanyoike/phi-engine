use crate::{CursorMode, CursorState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LockStatus {
    Headless,
    Waiting,
    Requested,
    Starting,
    Locked,
}

/// The requested cursor mode and the state that the player has.
#[derive(Debug)]
pub struct Cursor {
    mode: CursorMode,
    free_in_menus: bool,
    menu_open: bool,
    lock: LockStatus,
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            mode: CursorMode::Free,
            free_in_menus: true,
            menu_open: false,
            lock: LockStatus::Headless,
        }
    }
}

impl Cursor {
    pub fn set_mode(&mut self, mode: CursorMode, free_in_menus: bool) {
        let was_needed = self.lock_needed();
        self.mode = mode;
        self.free_in_menus = free_in_menus;
        self.update_request(was_needed);
    }

    pub fn mode(&self) -> CursorMode {
        self.mode
    }

    pub fn state(&self) -> CursorState {
        match self.mode {
            CursorMode::Free => CursorState::Free,
            CursorMode::Hidden => CursorState::Hidden,
            CursorMode::Locked if !self.lock_needed() => CursorState::Free,
            CursorMode::Locked
                if matches!(self.lock, LockStatus::Headless | LockStatus::Locked) =>
            {
                CursorState::Locked
            }
            CursorMode::Locked => CursorState::Pending,
        }
    }

    pub fn set_menu_open(&mut self, open: bool) {
        let was_needed = self.lock_needed();
        self.menu_open = open;
        self.update_request(was_needed);
    }

    /// A window host must confirm the lock. The headless engine needs no confirmation.
    pub fn use_window_host(&mut self) {
        if self.lock == LockStatus::Headless {
            self.lock = if self.lock_needed() {
                LockStatus::Requested
            } else {
                LockStatus::Waiting
            };
        }
    }

    /// Takes a new request for the platform. A request that is starting does not repeat.
    pub fn take_lock_request(&mut self) -> bool {
        if self.lock != LockStatus::Requested {
            return false;
        }
        self.lock = LockStatus::Starting;
        true
    }

    pub fn lock_started(&mut self) {
        if self.lock != LockStatus::Headless && self.lock_needed() {
            self.lock = LockStatus::Locked;
        }
    }

    pub fn lock_ended(&mut self) {
        if self.lock != LockStatus::Headless {
            self.lock = LockStatus::Waiting;
        }
    }

    pub fn try_lock_again(&mut self) {
        if self.lock == LockStatus::Waiting && self.lock_needed() {
            self.lock = LockStatus::Requested;
        }
    }

    fn lock_needed(&self) -> bool {
        self.mode == CursorMode::Locked && !(self.free_in_menus && self.menu_open)
    }

    fn update_request(&mut self, was_needed: bool) {
        if self.lock == LockStatus::Headless {
            return;
        }
        if !self.lock_needed() {
            self.lock = LockStatus::Waiting;
        } else if !was_needed {
            self.lock = LockStatus::Requested;
        }
    }
}
