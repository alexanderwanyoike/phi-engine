use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;
use serde_json::json;

fn load(settings: &str) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        &format!("[project]\nname = 'Views'\n{settings}"),
        BTreeMap::from([("scenes/main.scn".to_owned(), "{}".to_owned())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

#[test]
fn the_project_reads_two_render_textures_and_two_view_layers() {
    let project = load(
        r#"
[render]
view_layers = ["portal", "minimap"]
[render_textures.portal-view]
scale = 0.5
[render_textures.map]
size = [256, 128]
"#,
    )
    .unwrap();
    let manifest = serde_json::to_value(&project.manifest).unwrap();
    assert_eq!(
        manifest["render"]["view_layers"],
        json!(["portal", "minimap"])
    );
    assert_eq!(
        manifest["render_textures"]["portal-view"],
        json!({"scale":0.5})
    );
    assert_eq!(
        manifest["render_textures"]["map"],
        json!({"size":[256,128]})
    );
}

#[test]
fn an_empty_render_texture_table_uses_window_scale_one() {
    let manifest =
        serde_json::to_value(load("[render_textures.portal-view]\n").unwrap().manifest).unwrap();
    assert_eq!(
        manifest["render_textures"]["portal-view"],
        json!({"scale":1.0})
    );
}

fn error(settings: &str, expected: &[&str]) {
    let error = load(settings)
        .expect_err("invalid render settings")
        .to_string();
    for word in expected {
        assert!(error.contains(word), "{word:?} missing in {error}");
    }
}

#[test]
fn a_render_texture_cannot_have_scale_and_size() {
    error(
        "[render_textures.map]\nscale = 1.0\nsize = [256, 256]\n",
        &["render_textures", "map", "scale", "size"],
    );
}

#[test]
fn render_texture_scale_has_a_finite_range() {
    for scale in ["0.09", "2.1", "nan", "inf"] {
        error(
            &format!("[render_textures.map]\nscale = {scale}\n"),
            &["render_textures", "map", "0.1", "2"],
        );
    }
}

#[test]
fn a_render_texture_has_positive_pixel_dimensions() {
    error(
        "[render_textures.map]\nsize = [0, 256]\n",
        &["render_textures", "map", "positive"],
    );
    error(
        "[render_textures.map]\nsize = [256, 0]\n",
        &["render_textures", "map", "positive"],
    );
}

#[test]
fn a_duplicate_render_texture_name_is_an_error() {
    error(
        "[render_textures.map]\nscale = 1.0\n[render_textures.map]\nsize = [256, 256]\n",
        &["map", "duplicate"],
    );
}

#[test]
fn view_layers_reserve_default_and_allow_only_31_more_names() {
    error(
        "[render]\nview_layers = ['default']\n",
        &["view_layers", "default", "reserved"],
    );
    let layers = (0..32)
        .map(|index| format!("layer{index}"))
        .collect::<Vec<_>>();
    error(
        &format!("[render]\nview_layers = {}\n", json!(layers)),
        &["view_layers", "31"],
    );
}

#[test]
fn view_layers_refuse_duplicate_and_empty_names() {
    error(
        "[render]\nview_layers = ['portal', 'portal']\n",
        &["view_layers", "portal", "duplicate"],
    );
    error("[render]\nview_layers = [' ']\n", &["view_layers", "empty"]);
}
