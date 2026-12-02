//! `phi build --web`: the folder of static files of a web game.

mod engine_source;
mod file_list;
mod gzip_report;
mod output_folder;
mod sdk_package;
mod tool;
mod toolchain;
mod web_build_args;
mod web_build_error;

use phi_engine::script::{bundle_script, check_bundle, BundleStyle, COMMONJS_SHIM};
use phi_engine::ui::BUNDLED_FONT_LICENSE;
use phi_engine::{ProjectSources, MANIFEST_FILE};

use engine_source::EngineSource;
use file_list::FileList;
use gzip_report::GzipReport;
use output_folder::OutputFolder;
use sdk_package::require_sdk_package;
use toolchain::Toolchain;
pub use web_build_args::WebBuildArgs;
pub use web_build_error::WebBuildError;

/// The folder in the build for the project files, other than the engine and page files.
const GAME_FOLDER: &str = "game";
const PLACEHOLDER_PAGE: &str = include_str!("../web/index.html");

/// Makes the web build, shows the gzip size of each file, and checks the size limit.
pub fn build(args: &WebBuildArgs) -> Result<(), WebBuildError> {
    let engine = EngineSource::of_this_phi()?;
    let tools = Toolchain::new(&engine.wasm_bindgen_version()?);
    tools.check()?;
    let project = ProjectSources::read(&args.project)?;
    require_sdk_package(&args.project)?;
    let scripts_entry = args.project.join(&project.manifest.project.scripts_entry);
    let scripts = bundle_script(&scripts_entry, BundleStyle::Minified)?;
    check_bundle(&scripts)?;

    let out = OutputFolder::prepare(&args.out)?;
    out.write(
        &format!("{GAME_FOLDER}/{MANIFEST_FILE}"),
        &project.manifest_text,
    )?;
    for (path, text) in &project.scenes {
        out.write(&format!("{GAME_FOLDER}/{path}"), text)?;
    }
    for (path, bytes) in &project.fonts {
        out.write(&format!("{GAME_FOLDER}/{path}"), bytes)?;
    }
    out.write(
        &format!("{GAME_FOLDER}/fonts/OFL.txt"),
        BUNDLED_FONT_LICENSE,
    )?;
    out.write(&format!("{GAME_FOLDER}/scripts.js"), scripts)?;
    out.write(&format!("{GAME_FOLDER}/shim.js"), COMMONJS_SHIM)?;
    out.write("index.html", PLACEHOLDER_PAGE)?;
    engine.build(&tools, &out)?;

    let files = FileList::of(&out)?;
    files.write(&out)?;
    let report = GzipReport::measure(&out)?;
    println!("{report}");
    report.check_limit(project.manifest.web.max_gzip_kb)
}
