use js_sys::Promise;
use phi_asset::AssetServer;
use phi_core::App;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

use crate::ProjectError;

pub(crate) async fn wait_for_assets(app: &mut App) -> Result<(), ProjectError> {
    loop {
        let server = app.world.resource_or_default::<AssetServer>();
        server.poll();
        if !server.is_holding() {
            return Ok(());
        }
        wait_for_browser_frame().await?;
    }
}

pub async fn wait_for_browser_frame() -> Result<(), ProjectError> {
    let window =
        web_sys::window().ok_or_else(|| ProjectError::AssetWait("no browser window".into()))?;
    let promise = Promise::new(&mut |resolve, reject| {
        if let Err(error) = window.request_animation_frame(&resolve) {
            if let Err(error) = reject.call1(&JsValue::UNDEFINED, &error) {
                tracing::error!(?error, "cannot reject the asset wait");
            }
        }
    });
    JsFuture::from(promise)
        .await
        .map_err(|error| ProjectError::AssetWait(format!("{error:?}")))?;
    Ok(())
}
