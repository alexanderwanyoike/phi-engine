use super::*;

pub(super) fn game(name: &str) -> (PathBuf, PathBuf) {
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

pub(super) fn add_sky(project: &Path, shader: &str) {
    fs::write(
        project.join("assets/sub/sky.mat"),
        r#"{"kind":"sky","shader":"assets/sub/sky.wesl"}"#,
    )
    .unwrap();
    fs::write(project.join("assets/sub/sky.wesl"), shader).unwrap();
    write_names(project);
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
