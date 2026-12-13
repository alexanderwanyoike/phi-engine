//! `phi build --web`: the folder of static files of a web game.

mod controls;
mod embedded_engine;
mod engine_files;
mod engine_source;
mod file_list;
mod gzip_report;
mod loader_page;
mod output_folder;
mod sdk_package;
mod shaders;
mod tool;
mod toolchain;
mod web_backend;
mod web_build_args;
mod web_build_error;

use std::path::Path;

use phi_engine::script::{bundle_script, check_bundle, require_bun, BundleStyle, COMMONJS_SHIM};
use phi_engine::ui::BUNDLED_FONT_LICENSE;
use phi_engine::{ProjectError, ProjectSources, MANIFEST_FILE};

use crate::names_file_error::NamesFileError;

use engine_files::EngineFiles;
use engine_source::EngineSource;
use file_list::FileList;
use gzip_report::GzipReport;
use loader_page::write_loader_page;
use output_folder::OutputFolder;
use sdk_package::require_sdk_package;
pub use web_build_args::WebBuildArgs;
pub use web_build_error::WebBuildError;

/// The folder in the build for the project files, other than the engine and page files.
const GAME_FOLDER: &str = "game";
/// The picture in the project folder that the loader page shows before Play.
const SCREENSHOT: &str = "screenshot.webp";

/// Makes the three web builds and shows the gzip package total for each level.
pub fn build(args: &WebBuildArgs) -> Result<(), WebBuildError> {
    let engine = EngineFiles::of_this_phi()?;
    require_bun()?;
    engine.check_tools()?;
    let project = ProjectSources::read(&args.project)?;
    check_removed_size_limit(&project.manifest_text)?;
    require_sdk_package(&args.project)?;
    NamesFileError::check(project.check_names_file(&args.project)?)?;
    let scripts_entry = args.project.join(&project.manifest.project.scripts_entry);
    let scripts = bundle_script(&scripts_entry, BundleStyle::Minified)?;
    check_bundle(&scripts)?;
    let screenshot = read_screenshot(&args.project)?;

    let shaders = shaders::compose(&project, &args.project)?;
    let out = OutputFolder::prepare(&args.out)?;
    for (path, shader) in shaders {
        out.write(&format!("{GAME_FOLDER}/{path}"), shader.wgsl())?;
    }
    out.write(
        &format!("{GAME_FOLDER}/{MANIFEST_FILE}"),
        &project.manifest_text,
    )?;
    for (path, text) in &project.scenes {
        out.write(&format!("{GAME_FOLDER}/{path}"), text)?;
    }
    for (path, text) in &project.prefabs {
        out.write(&format!("{GAME_FOLDER}/{path}"), text)?;
    }
    for (path, bytes) in &project.fonts {
        out.write(&format!("{GAME_FOLDER}/{path}"), bytes)?;
    }
    for path in &project.assets {
        let bytes = project.read_asset(&args.project, path)?;
        out.write(&format!("{GAME_FOLDER}/{path}"), bytes)?;
    }
    out.write(
        &format!("{GAME_FOLDER}/fonts/OFL.txt"),
        BUNDLED_FONT_LICENSE,
    )?;
    out.write(&format!("{GAME_FOLDER}/scripts.js"), scripts)?;
    out.write(&format!("{GAME_FOLDER}/shim.js"), COMMONJS_SHIM)?;
    out.write(SCREENSHOT, screenshot)?;
    write_loader_page(&out, &project.manifest)?;
    engine.write(&out)?;

    let files = FileList::of(&out)?;
    files.write(&out, &project)?;
    let report = GzipReport::measure(&out)?;
    println!("{report}");
    Ok(())
}

/// Compiles the engine files from the source of this phi into the folder, with the same code
/// as a web build. A release build puts these files in phi.
pub fn build_engine_files(out: &Path) -> Result<(), WebBuildError> {
    let source = EngineSource::of_this_phi()?;
    source.check_tools()?;
    source.build(out)?;
    engine_files::write_tonemap_licenses(out)
}

fn check_removed_size_limit(manifest: &str) -> Result<(), WebBuildError> {
    let table: toml::Table = toml::from_str(manifest).map_err(|source| ProjectError::Toml {
        path: Path::new(MANIFEST_FILE).to_path_buf(),
        source,
    })?;
    if table
        .get("web")
        .and_then(toml::Value::as_table)
        .is_some_and(|web| web.contains_key("max_gzip_kb"))
    {
        return Err(WebBuildError::RemovedSizeLimit);
    }
    Ok(())
}

fn read_screenshot(project: &Path) -> Result<Vec<u8>, WebBuildError> {
    let path = project.join(SCREENSHOT);
    std::fs::read(&path).map_err(|source| match source.kind() {
        std::io::ErrorKind::NotFound => WebBuildError::NoScreenshot(path),
        _ => WebBuildError::Io { path, source },
    })
}
