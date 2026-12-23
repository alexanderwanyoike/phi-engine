use std::{cell::Cell, rc::Rc};

use js_sys::Promise;
use wasm_bindgen::{prelude::wasm_bindgen, JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Document, Element, HtmlCanvasElement};
use winit::event_loop::EventLoopProxy;

use crate::{
    fullscreen_sync::FullscreenRequest,
    host_event::HostEvent,
    user_activation::{has_user_activation, user_activation},
    web_listener::WebListener,
    HostError,
};

#[wasm_bindgen]
extern "C" {
    // The functions of `web_sys` drop the promise, and then a refusal is an error of the page.
    #[wasm_bindgen(extends = HtmlCanvasElement)]
    type FullscreenCanvas;

    #[wasm_bindgen(method, catch, js_name = requestFullscreen)]
    fn request_fullscreen_promise(this: &FullscreenCanvas) -> Result<Promise, JsValue>;

    #[wasm_bindgen(extends = Document)]
    type FullscreenDocument;

    #[wasm_bindgen(method, catch, js_name = exitFullscreen)]
    fn exit_fullscreen_promise(this: &FullscreenDocument) -> Result<Promise, JsValue>;
}

/// Puts the canvas in fullscreen. The DOM owns the state, and the display control follows it.
pub(crate) struct WebFullscreen {
    shared: Rc<BrowserFullscreen>,
    _listeners: Vec<WebListener>,
}

impl WebFullscreen {
    pub(crate) fn new(
        canvas: HtmlCanvasElement,
        proxy: EventLoopProxy<HostEvent>,
    ) -> Result<Self, HostError> {
        let document = canvas
            .owner_document()
            .ok_or_else(|| HostError::Page("the canvas has no document".to_owned()))?;
        let shared = Rc::new(BrowserFullscreen {
            canvas,
            document,
            proxy,
            state: Cell::new(State::default()),
        });
        let mut listeners = vec![WebListener::new(&shared.document, "fullscreenchange", {
            let fullscreen = Rc::clone(&shared);
            move |_| fullscreen.changed()
        })?];
        // A touch gives the page its activation only at the end of the press.
        for event in ["pointerdown", "pointerup", "keydown"] {
            let fullscreen = Rc::clone(&shared);
            listeners.push(WebListener::new(&shared.canvas, event, move |_| {
                fullscreen.request_if_wanted();
            })?);
        }
        Ok(Self {
            shared,
            _listeners: listeners,
        })
    }

    /// Whether this page can start fullscreen. It needs the user activation to know the time at
    /// which the browser accepts a request.
    pub(crate) fn is_permitted(&self) -> bool {
        let document = &self.shared.document;
        document.fullscreen_enabled() && user_activation(document).is_some()
    }
}

impl FullscreenRequest for WebFullscreen {
    fn is_active(&self) -> bool {
        self.shared.has_fullscreen() && !self.shared.state.get().leaves
    }

    fn is_wanted(&self) -> bool {
        self.shared.state.get().is_wanted
    }

    /// A request starts now if the browser permits it, or else at the next click or key press.
    fn set_wanted(&self, is_wanted: bool) {
        self.shared.set_wanted(is_wanted);
    }
}

impl Drop for WebFullscreen {
    fn drop(&mut self) {
        self.set_wanted(false);
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Request {
    #[default]
    None,
    /// The browser did not answer yet.
    Sent,
    /// No new request comes until the display control takes the old one back.
    Refused,
}

#[derive(Clone, Copy, Default)]
struct State {
    is_wanted: bool,
    request: Request,
    /// The game asked the browser to leave fullscreen.
    leaves: bool,
}

struct BrowserFullscreen {
    canvas: HtmlCanvasElement,
    document: Document,
    proxy: EventLoopProxy<HostEvent>,
    state: Cell<State>,
}

impl BrowserFullscreen {
    fn has_fullscreen(&self) -> bool {
        let canvas: &Element = self.canvas.as_ref();
        self.document.fullscreen_element().as_ref() == Some(canvas)
    }

    fn update(&self, change: impl FnOnce(&mut State)) {
        let mut state = self.state.get();
        change(&mut state);
        self.state.set(state);
    }

    fn set_wanted(self: &Rc<Self>, is_wanted: bool) {
        self.update(|state| state.is_wanted = is_wanted);
        if is_wanted {
            self.request_if_wanted();
        } else {
            if self.state.get().request == Request::Refused {
                self.update(|state| state.request = Request::None);
            }
            self.leave_if_active();
        }
    }

    fn request_if_wanted(self: &Rc<Self>) {
        let state = self.state.get();
        if !state.is_wanted
            || state.request != Request::None
            || self.has_fullscreen()
            || !has_user_activation(&self.document)
        {
            return;
        }
        self.update(|state| state.request = Request::Sent);
        let canvas = self.canvas.unchecked_ref::<FullscreenCanvas>();
        match canvas.request_fullscreen_promise() {
            Ok(promise) => {
                let fullscreen = Rc::clone(self);
                spawn_local(async move {
                    match JsFuture::from(promise).await {
                        Ok(_) => fullscreen.started(),
                        Err(error) => fullscreen.refused(&error),
                    }
                });
            }
            Err(error) => self.refused(&error),
        }
    }

    fn leave_if_active(self: &Rc<Self>) {
        if !self.has_fullscreen() || self.state.get().leaves {
            return;
        }
        self.update(|state| state.leaves = true);
        let document = self.document.unchecked_ref::<FullscreenDocument>();
        match document.exit_fullscreen_promise() {
            Ok(promise) => {
                let fullscreen = Rc::clone(self);
                spawn_local(async move {
                    if let Err(error) = JsFuture::from(promise).await {
                        fullscreen.stayed(&error);
                    }
                });
            }
            Err(error) => self.stayed(&error),
        }
    }

    fn stayed(&self, error: &JsValue) {
        tracing::warn!(?error, "The browser did not leave fullscreen");
        self.update(|state| state.leaves = false);
    }

    /// The answer to a request. The event can come before it or after it.
    fn started(self: &Rc<Self>) {
        self.update(|state| state.request = Request::None);
        if !self.state.get().is_wanted {
            self.leave_if_active();
        }
    }

    fn changed(self: &Rc<Self>) {
        if !self.has_fullscreen() {
            self.update(|state| state.leaves = false);
        } else if self.state.get().request == Request::Sent {
            self.started();
        }
        self.send(HostEvent::FullscreenChanged);
    }

    fn refused(&self, error: &JsValue) {
        tracing::warn!(?error, "The browser refused fullscreen");
        let was_wanted = self.state.get().is_wanted;
        let request = if was_wanted {
            Request::Refused
        } else {
            Request::None
        };
        self.update(|state| state.request = request);
        if was_wanted {
            self.send(HostEvent::FullscreenRefused);
        }
    }

    fn send(&self, event: HostEvent) {
        if self.proxy.send_event(event).is_err() {
            tracing::debug!("The game stopped before the fullscreen state changed");
        }
    }
}
