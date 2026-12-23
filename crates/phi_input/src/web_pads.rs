use js_sys::{Array, Object, Promise, Reflect};
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};

use crate::browser_motors::{BrowserPad, BrowserPads};
use crate::motor_levels::MotorLevels;

// web-sys has the vibration of a gamepad only with the build flag `web_sys_unstable_apis`.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = navigator, js_name = getGamepads)]
    fn get_gamepads() -> Result<Array, JsValue>;

    type WebPad;

    #[wasm_bindgen(method, getter)]
    fn index(this: &WebPad) -> u32;

    #[wasm_bindgen(method, getter)]
    fn connected(this: &WebPad) -> bool;

    #[wasm_bindgen(method, getter)]
    fn timestamp(this: &WebPad) -> f64;

    #[wasm_bindgen(method, getter, js_name = vibrationActuator)]
    fn vibration_actuator(this: &WebPad) -> Option<Actuator>;

    pub(crate) type Actuator;

    #[wasm_bindgen(method, getter)]
    fn effects(this: &Actuator) -> Option<Array>;

    #[wasm_bindgen(catch, method, js_name = playEffect)]
    fn play_effect(this: &Actuator, kind: &str, params: &Object) -> Result<Promise, JsValue>;

    #[wasm_bindgen(catch, method)]
    fn reset(this: &Actuator) -> Result<Promise, JsValue>;
}

/// The Gamepad API of the page.
pub(crate) struct WebPads;

impl BrowserPads for WebPads {
    type Actuator = Actuator;

    fn has_vibration(&self) -> bool {
        let gamepad = Reflect::get(&js_sys::global(), &"Gamepad".into()).ok();
        let prototype = gamepad
            .filter(JsValue::is_function)
            .and_then(|gamepad| Reflect::get(&gamepad, &"prototype".into()).ok());
        prototype.is_some_and(|prototype| {
            Reflect::has(&prototype, &"vibrationActuator".into()).unwrap_or(false)
        })
    }

    fn connected(&self) -> Vec<BrowserPad<Actuator>> {
        let Ok(list) = get_gamepads() else {
            return Vec::new();
        };
        list.iter()
            .filter(JsValue::is_object)
            .map(JsCast::unchecked_into::<WebPad>)
            .filter(WebPad::connected)
            .map(|pad| {
                let actuator = pad.vibration_actuator();
                let dual_rumble = actuator
                    .as_ref()
                    .and_then(Actuator::effects)
                    .is_none_or(|effects| effects.includes(&"dual-rumble".into(), 0));
                BrowserPad {
                    index: pad.index(),
                    timestamp: pad.timestamp(),
                    actuator,
                    dual_rumble,
                }
            })
            .collect()
    }

    fn play(&self, actuator: &Actuator, levels: MotorLevels, milliseconds: f64) {
        let params = Object::new();
        for (key, value) in [
            ("duration", milliseconds),
            ("strongMagnitude", f64::from(levels.low())),
            ("weakMagnitude", f64::from(levels.high())),
        ] {
            Reflect::set(&params, &key.into(), &value.into())
                .expect("a new object takes each field");
        }
        handle(actuator.play_effect("dual-rumble", &params));
    }

    fn reset(&self, actuator: &Actuator) {
        handle(actuator.reset());
    }
}

fn handle(started: Result<Promise, JsValue>) {
    if let Ok(promise) = started {
        spawn_local(async move {
            let _ = JsFuture::from(promise).await;
        });
    }
}
