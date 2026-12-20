use super::*;

fn game(name: &str) -> (PathBuf, PathBuf) {
    let folder = work_folder(name);
    let project = folder.join("game");
    copy_project_with_sdk("web_two_scenes", &project);
    let assets = project.join("assets/sub");
    fs::create_dir_all(&assets).unwrap();
    fs::write(assets.join("game.mat"),
        r#"{"kind":"mesh","shader":"assets/sub/game.wesl","passes":[{"shader":"assets/sub/game.wesl"}]}"#).unwrap();
    fs::write(
        assets.join("tone.mat"),
        r#"{"kind":"screen","shader":"assets/sub/tone.wesl"}"#,
    )
    .unwrap();
    fs::write(
        assets.join("game.wesl"),
        "import phi::material::hooks::Vertex; fn vertex(v: Vertex) -> Vertex { return v; }",
    )
    .unwrap();
    fs::write(assets.join("tone.wesl"), "import phi::screen::ScreenInput; fn screen(s: ScreenInput) -> vec4<f32> { return s.color; }").unwrap();
    write_names(&project);
    (project, folder.join("out"))
}

#[test]
fn the_web_build_composes_every_use_and_lists_the_wgsl_files() {
    let (project, out) = game("composed");
    let output = build_web(&project, &out);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let index: Value = serde_json::from_slice(&fs::read(out.join("files.json")).unwrap()).unwrap();
    let entries = index["files"].as_array().unwrap();
    for level in ["full", "standard"] {
        let index = out.join(format!("game/composed/assets/sub/game.wesl.{level}.json"));
        let symbols: Value = serde_json::from_slice(&fs::read(index).unwrap()).unwrap();
        for variant in symbols.as_object().unwrap().values() {
            assert!(variant.get("material_layout").is_none());
            assert!(variant.get("frame_inputs").is_none());
            assert!(variant.get("active_textures").is_none());
        }
        let check = |file: &str, usage: &str, entry: &str| {
            let path = format!("game/composed/assets/sub/{file}.wesl.{usage}.{level}.wgsl");
            let source =
                fs::read_to_string(out.join(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
            assert!(
                source.contains(entry) && !source.contains("import phi::"),
                "{path}"
            );
            assert!(
                entries
                    .iter()
                    .any(|v| v["path"] == path && v["size"] == source.len()),
                "{path}"
            );
        };
        check("tone", "screen", "fs_screen");
        for suffix in ["", "-skinned"] {
            for usage in ["forward", "pass", "shadow"] {
                check("game", &format!("{usage}{suffix}"), "@vertex");
            }
            if level == "full" {
                check("game", &format!("ao{suffix}"), "fs_ao_prepass");
            }
        }
    }
}

#[test]
fn an_invalid_unused_material_stops_the_build_before_it_replaces_the_output() {
    let (project, out) = game("bad_shader");
    fs::write(project.join("assets/sub/tone.wesl"), "fn screen( {").unwrap();
    let output = build_web(&project, &out);
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && message.contains("assets/sub/tone.wesl:1:"),
        "{message}"
    );
    assert!(!out.exists());
}

fn reject_layout_change(condition: &str, expected: &str) {
    let (project, out) = game(condition);
    let source = format!(
        r#"import phi::material::hooks::Vertex;
struct Params {{ width: f32 }}
@if({condition}) @group(3) @binding(10) var<uniform> params: Params;
fn vertex(input: Vertex) -> Vertex {{
    var out = input;
    @if({condition}) {{ out.position.x += params.width; }}
    return out;
}}"#
    );
    fs::write(project.join("assets/sub/game.wesl"), source).unwrap();
    let output = build_web(&project, &out);
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "accepted {condition}");
    assert!(
        error.contains("assets/sub/game.wesl") && error.contains(expected),
        "{error}"
    );
    assert!(!out.exists());
}

#[test]
fn skinned_meshes_must_use_the_rigid_bindings() {
    reject_layout_change(
        "skinned",
        "parameter bindings must match on rigid and skinned meshes",
    );
}

#[test]
fn shadow_draws_must_use_the_forward_bindings() {
    reject_layout_change(
        "shadow_depth",
        "parameter bindings must match in forward and depth passes",
    );
}

fn add_sky(project: &Path, shader: &str) {
    fs::write(
        project.join("assets/sub/sky.mat"),
        r#"{"kind":"sky","shader":"assets/sub/sky.wesl"}"#,
    )
    .unwrap();
    fs::write(project.join("assets/sub/sky.wesl"), shader).unwrap();
    write_names(project);
}

#[test]
fn a_sky_material_gets_the_sky_variant_for_full_and_standard() {
    let (project, out) = game("sky_variant");
    add_sky(
        &project,
        "import phi::sky::SkyInput; fn sky(input: SkyInput) -> vec3<f32> { return input.ray; }",
    );
    let output = build_web(&project, &out);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let index: Value = serde_json::from_slice(&fs::read(out.join("files.json")).unwrap()).unwrap();
    let entries = index["files"].as_array().unwrap();
    for level in ["full", "standard"] {
        let index = out.join(format!("game/composed/assets/sub/sky.wesl.{level}.json"));
        let symbols: Value = serde_json::from_slice(&fs::read(&index).unwrap()).unwrap();
        let usages: Vec<&String> = symbols.as_object().unwrap().keys().collect();
        assert_eq!(usages, ["sky"], "{}", index.display());
        let path = format!("game/composed/assets/sub/sky.wesl.sky.{level}.wgsl");
        let source = fs::read_to_string(out.join(&path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert!(
            source.contains("fs_sky") && !source.contains("import phi::"),
            "{path}"
        );
        assert!(
            entries
                .iter()
                .any(|v| v["path"] == path && v["size"] == source.len()),
            "{path}"
        );
    }
}

#[test]
fn a_bad_sky_shader_stops_the_build_with_its_file_and_line() {
    let (project, out) = game("bad_sky");
    add_sky(
        &project,
        "import phi::sky::SkyInput;\nfn sky(input: SkyInput) -> vec3<f32> {\n    return vec3<f32>(;\n}",
    );
    let output = build_web(&project, &out);
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success() && message.contains("assets/sub/sky.wesl:3:"),
        "{message}"
    );
    assert!(!out.exists());
}
