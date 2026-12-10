use std::error::Error;
use std::io;
use std::path::PathBuf;

use phi_engine::render::{with_current_frame, HeadlessRenderer, RenderLevel};
use phi_engine::LoadedProject;
use phi_render_cpu::CpuRenderer;
use phi_script::ScriptRuntime;
use phi_ui::UiViewport;

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "give the animation fixture"))?;
    let levels_path = folder.join("reference-levels.json");
    match std::fs::remove_file(&levels_path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let project = LoadedProject::load(&folder)?;
    let config = project.window_config();
    let mut app = project.build_app(true)?;
    app.world
        .resource_or_default::<UiViewport>()
        .resize(config.width, config.height, 1.0);
    app.startup();
    app.step_frames(2, 1.0 / 60.0);
    if let Some(error) = app
        .world
        .get_resource::<ScriptRuntime>()
        .and_then(ScriptRuntime::first_error)
    {
        return Err(io::Error::other(error.to_owned()).into());
    }

    let mut standard =
        HeadlessRenderer::new_with_level(config.width, config.height, Some(RenderLevel::Standard))?;
    let actual_standard = standard.caps().level;
    if actual_standard != RenderLevel::Standard {
        return Err(io::Error::other("the Standard reference needs a Standard renderer").into());
    }
    with_current_frame(&mut app.world, |frame, fonts| {
        standard.render_to_png(frame, fonts, folder.join("reference-standard.png"))
    })?;

    let mut basic = CpuRenderer::new(config.width, config.height)?;
    with_current_frame(&mut app.world, |frame, fonts| {
        basic.render_to_png(frame, fonts, folder.join("reference-basic.png"))
    })?;
    std::fs::write(
        levels_path,
        serde_json::to_vec(&serde_json::json!({
            "standard": actual_standard,
            "basic": basic.stats().level,
        }))?,
    )?;
    Ok(())
}
