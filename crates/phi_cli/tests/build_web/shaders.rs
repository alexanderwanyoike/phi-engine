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
