//! Throwaway trial of two WGSL composers on the Phi PBR shader. Not for merge.
use naga::valid::{Capabilities, ModuleInfo, ValidationFlags, Validator};

#[cfg(feature = "oil")]
pub mod oil;
#[cfg(feature = "wesl")]
pub mod wesl_composer;

pub mod built {
    include!(concat!(env!("OUT_DIR"), "/built.rs"));
}

pub const BUILD_TIMING: &str = include_str!(concat!(env!("OUT_DIR"), "/build_timing.txt"));

pub const OIL_LIGHTING: &str = include_str!("../shaders/naga_oil/lighting.wgsl");
pub const OIL_PBR: &str = include_str!("../shaders/naga_oil/pbr3d.wgsl");
pub const WESL_LIGHTING: &str = include_str!("../shaders/wesl/lighting.wesl");
pub const WESL_PBR: &str = include_str!("../shaders/wesl/pbr3d.wesl");

pub fn parse(wgsl: &str) -> Result<naga::Module, String> {
    naga::front::wgsl::parse_str(wgsl).map_err(|e| e.emit_to_string(wgsl))
}

/// Validation with the empty capability set, as on WebGL2.
pub fn validate(module: &naga::Module) -> Result<ModuleInfo, String> {
    Validator::new(ValidationFlags::all(), Capabilities::empty())
        .validate(module)
        .map_err(|e| format!("{e:?}"))
}

/// The GLSL ES 3.00 that wgpu gives to WebGL2.
pub fn glsl_es(
    module: &naga::Module,
    info: &ModuleInfo,
    stage: naga::ShaderStage,
    entry: &str,
) -> Result<String, String> {
    use naga::back::glsl;
    let options = glsl::Options {
        version: glsl::Version::Embedded { version: 300, is_webgl: true },
        ..Default::default()
    };
    let pipeline = glsl::PipelineOptions {
        shader_stage: stage,
        entry_point: entry.to_string(),
        multiview: None,
    };
    let mut out = String::new();
    let mut writer = glsl::Writer::new(
        &mut out,
        module,
        info,
        &options,
        &pipeline,
        naga::proc::BoundsCheckPolicies::default(),
    )
    .map_err(|e| e.to_string())?;
    writer.write().map_err(|e| e.to_string())?;
    Ok(out)
}

/// What a web build does with the PBR shader: get a module, validate it, write GLSL ES.
pub fn web_path(full: bool) -> Result<usize, String> {
    #[cfg(feature = "oil")]
    let module = oil::compose_module(
        &oil::Source { path: "lighting.wgsl", text: OIL_LIGHTING },
        &oil::Source { path: "pbr3d.wgsl", text: OIL_PBR },
        full,
    )?;
    #[cfg(all(feature = "wesl", not(feature = "oil")))]
    let module = parse(&wesl_composer::compose_virtual(WESL_LIGHTING, WESL_PBR, full)?)?;
    #[cfg(not(any(feature = "oil", feature = "wesl")))]
    let module = parse(if full { built::OIL_FULL } else { built::OIL_STANDARD })?;
    let info = validate(&module)?;
    let vs = glsl_es(&module, &info, naga::ShaderStage::Vertex, "vs_main")?;
    let fs = glsl_es(&module, &info, naga::ShaderStage::Fragment, "fs_main")?;
    Ok(vs.len() + fs.len())
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn trial_run(full: u32) -> u32 {
    web_path(full != 0).map_or(0, |n| n as u32)
}
