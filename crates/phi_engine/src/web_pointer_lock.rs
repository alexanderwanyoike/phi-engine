use std::{cell::Cell, rc::Rc};

use js_sys::{Object, Promise, Reflect};
use phi_input::{Cursor, CursorState};
use wasm_bindgen::{closure::Closure, prelude::wasm_bindgen, JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    Document, DomException, Element, Event, EventTarget, HtmlCanvasElement, KeyboardEvent,
};
use winit::{event_loop::EventLoopProxy, window::Window};

use crate::{
    host_event::HostEvent,
    pointer_lock_change::{PointerLockChange, ReleaseReason},
    HostError,
};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = HtmlCanvasElement)]
    type PointerLockCanvas;

    #[wasm_bindgen(method, catch, js_name = requestPointerLock)]
    fn request_raw(this: &PointerLockCanvas, options: &JsValue) -> Result<JsValue, JsValue>;

    #[wasm_bindgen(method, catch, js_name = requestPointerLock)]
    fn request_adjusted(this: &PointerLockCanvas) -> Result<JsValue, JsValue>;
}

/// The DOM owns the actual lock. The cursor resource changes only when the host gets its result.
pub(crate) struct WebPointerLock {
    shared: Rc<BrowserLock>,
    _listeners: Vec<Listener>,
    hidden: bool,
}

impl WebPointerLock {
    pub(crate) fn new(
        canvas: HtmlCanvasElement,
        proxy: EventLoopProxy<HostEvent>,
    ) -> Result<Self, HostError> {
        let document = canvas
            .owner_document()
            .ok_or_else(|| HostError::PointerLock("the canvas has no document".to_owned()))?;
        let shared = Rc::new(BrowserLock {
            canvas,
            document,
            proxy,
            state: Cell::new(LockState::default()),
        });
        let listeners = vec![
            Listener::new(&shared.document, "pointerlockchange", {
                let lock = Rc::clone(&shared);
                move |_| lock.changed()
            })?,
            Listener::new(&shared.document, "pointerlockerror", {
                let lock = Rc::clone(&shared);
                move |_| {
                    if !lock.state.get().awaits_promise {
                        lock.failed();
                    }
                }
            })?,
            Listener::new(&shared.canvas, "pointerdown", {
                let lock = Rc::clone(&shared);
                move |event| {
                    if event.is_trusted() {
                        lock.activated();
                    }
                }
            })?,
            Listener::new(&shared.canvas, "keydown", {
                let lock = Rc::clone(&shared);
                move |event| {
                    if event.is_trusted()
                        && event
                            .dyn_ref::<KeyboardEvent>()
                            .is_some_and(|key| key.key() != "Escape" && !key.repeat())
                    {
                        lock.activated();
                    }
                }
            })?,
        ];
        Ok(Self {
            shared,
            _listeners: listeners,
            hidden: false,
        })
    }

    pub(crate) fn sync(&mut self, cursor: &mut Cursor, window: &Window) {
        let state = cursor.state();
        let hidden = state == CursorState::Hidden;
        if hidden != self.hidden {
            window.set_cursor_visible(!hidden);
            self.hidden = hidden;
        }
        let wants_lock = matches!(state, CursorState::Pending | CursorState::Locked);
        self.shared.set_wanted(wants_lock, ReleaseReason::Mode);
        if wants_lock && cursor.take_lock_request() && self.shared.has_activation() {
            self.shared.request();
        }
    }

    pub(crate) fn release(&self) {
        self.shared.set_wanted(false, ReleaseReason::Focus);
    }
}

impl Drop for WebPointerLock {
    fn drop(&mut self) {
        self.release();
    }
}

#[derive(Clone, Copy, Default)]
struct LockState {
    wanted: bool,
    activated: bool,
    cancel_reason: ReleaseReason,
    requesting: bool,
    // A DOM request can finish after the host changes its desired cursor.
    cancelled_request: Option<ReleaseReason>,
    awaits_promise: bool,
    acquired: bool,
    releasing: Option<ReleaseReason>,
}

struct BrowserLock {
    canvas: HtmlCanvasElement,
    document: Document,
    proxy: EventLoopProxy<HostEvent>,
    state: Cell<LockState>,
}

impl BrowserLock {
    fn has_activation(&self) -> bool {
        self.state.get().activated
            && self.has_focus()
            && self.document.default_view().is_some_and(|window| {
                let activation = window.navigator().user_activation();
                let value: &JsValue = activation.as_ref();
                !value.is_undefined() && !value.is_null() && activation.is_active()
            })
    }

    fn has_focus(&self) -> bool {
        if self.document.hidden() {
            return false;
        }
        match self.document.has_focus() {
            Ok(focused) => focused,
            Err(error) => {
                tracing::warn!(?error, "Cannot read the document focus");
                false
            }
        }
    }

    fn owns_lock(&self) -> bool {
        self.document
            .pointer_lock_element()
            .is_some_and(|element| element == self.canvas.clone().unchecked_into::<Element>())
    }

    fn set_wanted(&self, wanted: bool, reason: ReleaseReason) {
        let mut state = self.state.get();
        state.wanted = wanted;
        if !wanted {
            state.cancel_reason = reason;
            if reason == ReleaseReason::Focus {
                state.activated = false;
            }
            if state.requesting
                && (state.cancelled_request.is_none() || reason == ReleaseReason::Focus)
            {
                state.cancelled_request = Some(reason);
            }
            if self.owns_lock() {
                let start_release = state.releasing.is_none();
                if state.releasing.is_none() || reason == ReleaseReason::Focus {
                    state.releasing = Some(reason);
                }
                self.state.set(state);
                if start_release {
                    self.document.exit_pointer_lock();
                }
                return;
            }
        }
        self.state.set(state);
    }

    fn activated(self: &Rc<Self>) {
        let mut state = self.state.get();
        state.activated = true;
        self.state.set(state);
        self.request();
    }

    fn request(self: &Rc<Self>) {
        let mut state = self.state.get();
        if !state.wanted || state.requesting || state.releasing.is_some() || self.owns_lock() {
            return;
        }
        state.requesting = true;
        state.cancelled_request = None;
        state.activated = false;
        self.state.set(state);
        self.start_request(true);
    }

    fn start_request(self: &Rc<Self>, raw: bool) {
        let canvas = self.canvas.unchecked_ref::<PointerLockCanvas>();
        let result = if raw {
            let options = Object::new();
            Reflect::set(
                &options,
                &JsValue::from_str("unadjustedMovement"),
                &JsValue::TRUE,
            )
            .and_then(|_| canvas.request_raw(&options))
        } else {
            canvas.request_adjusted()
        };
        match result {
            Ok(value) => {
                if let Ok(promise) = value.dyn_into::<Promise>() {
                    let mut state = self.state.get();
                    state.awaits_promise = true;
                    self.state.set(state);
                    let lock = Rc::clone(self);
                    spawn_local(async move {
                        if let Err(error) = JsFuture::from(promise).await {
                            lock.refused(&error, raw);
                        } else if !lock.state.get().wanted {
                            lock.set_wanted(false, lock.state.get().cancel_reason);
                        }
                    });
                }
            }
            Err(error) => self.refused(&error, raw),
        }
    }

    fn refused(self: &Rc<Self>, error: &JsValue, raw: bool) {
        let mut state = self.state.get();
        state.awaits_promise = false;
        self.state.set(state);
        if raw
            && state.wanted
            && state.cancelled_request.is_none()
            && error
                .dyn_ref::<DomException>()
                .is_some_and(|error| error.name() == "NotSupportedError")
        {
            self.start_request(false);
        } else {
            self.failed();
        }
    }

    fn changed(&self) {
        let mut state = self.state.get();
        if self.owns_lock() {
            state.acquired = true;
            state.requesting = false;
            state.awaits_promise = false;
            let cancelled = state.cancelled_request.take().or_else(|| {
                if !self.has_focus() {
                    Some(ReleaseReason::Focus)
                } else {
                    (!state.wanted).then_some(state.cancel_reason)
                }
            });
            self.state.set(state);
            if let Some(reason) = cancelled {
                self.set_wanted(false, reason);
            } else {
                self.send(PointerLockChange::Acquired);
            }
        } else if state.acquired || state.releasing.is_some() {
            let reason = state.releasing.unwrap_or_else(|| {
                if self.has_focus()
                    && self.document.active_element().is_some_and(|element| {
                        element == self.canvas.clone().unchecked_into::<Element>()
                    })
                {
                    ReleaseReason::Unrequested
                } else {
                    ReleaseReason::Focus
                }
            });
            state.acquired = false;
            state.releasing = None;
            if reason != ReleaseReason::Mode {
                state.activated = false;
            }
            self.state.set(state);
            self.send(PointerLockChange::Released(reason));
        }
    }

    fn failed(&self) {
        let mut state = self.state.get();
        if !state.requesting {
            return;
        }
        state.requesting = false;
        state.cancelled_request = None;
        state.awaits_promise = false;
        self.state.set(state);
        self.send(PointerLockChange::Failed);
    }

    fn send(&self, change: PointerLockChange) {
        if self
            .proxy
            .send_event(HostEvent::PointerLock(change))
            .is_err()
        {
            tracing::debug!("The game stopped before the pointer lock changed");
        }
    }
}

struct Listener {
    target: EventTarget,
    event: &'static str,
    handler: Closure<dyn FnMut(Event)>,
}

impl Listener {
    fn new(
        target: &EventTarget,
        event: &'static str,
        handler: impl FnMut(Event) + 'static,
    ) -> Result<Self, HostError> {
        let handler = Closure::wrap(Box::new(handler) as Box<dyn FnMut(Event)>);
        target
            .add_event_listener_with_callback(event, handler.as_ref().unchecked_ref())
            .map_err(|error| {
                HostError::PointerLock(format!("cannot listen for {event}: {error:?}"))
            })?;
        Ok(Self {
            target: target.clone(),
            event,
            handler,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        if let Err(error) = self
            .target
            .remove_event_listener_with_callback(self.event, self.handler.as_ref().unchecked_ref())
        {
            tracing::warn!(
                ?error,
                event = self.event,
                "Cannot remove pointer lock listener"
            );
        }
    }
}
