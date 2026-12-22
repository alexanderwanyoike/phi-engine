use super::shaders::{add_sky, game};
use super::*;

#[test]
fn a_javascript_project_builds_without_a_names_file() {
    let work = work_folder("javascript_names");
    let project = work.join("game");
    copy_fixture("web_two_scenes", &project);
    let names = project.join("phi-names.d.ts");
    fs::remove_file(&names).expect("a project with no names file");
    let manifest = project.join("phi.toml");
    let text = fs::read_to_string(&manifest).expect("phi.toml");
    fs::write(
        &manifest,
        text.replace("scripts/index.ts", "scripts/index.js"),
    )
    .expect("a JavaScript entry");
    let script = phi_engine::script::bundle_script(
        &project.join("scripts/index.ts"),
        phi_engine::script::BundleStyle::Minified,
    )
    .expect("a JavaScript bundle");
    fs::write(project.join("scripts/index.js"), script).expect("the JavaScript entry");

    let out = work.join("web");
    let output = build_web(&project, &out);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out.join("game/scripts.js").is_file());
    assert!(!names.exists());
}

#[test]
fn the_web_build_copies_the_font_files_that_phi_toml_lists() {
    let work = work_folder("fonts");
    let project = work.join("game");
    copy_project_with_sdk("web_two_scenes", &project);
    let font = fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../phi_ui/tests/fonts/CapFromH-Regular.ttf"),
    )
    .expect("a font file");
    fs::create_dir_all(project.join("fonts")).expect("the fonts folder");
    fs::write(project.join("fonts/Title.ttf"), &font).expect("the font of the project");
    let mut manifest = fs::read_to_string(project.join("phi.toml")).expect("phi.toml");
    manifest.push_str("\n[ui]\nfonts = [\"fonts/Title.ttf\"]\n");
    fs::write(project.join("phi.toml"), manifest).expect("the font in phi.toml");
    write_names(&project);
    let out = work.join("web");

    let output = build_web(&project, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");
    assert!(
        fs::read(out.join("game/fonts/Title.ttf")).ok() == Some(font),
        "game/fonts/Title.ttf is missing or is not the font of the project"
    );
    let list: Value =
        serde_json::from_str(&fs::read_to_string(out.join("files.json")).expect("the file list"))
            .expect("the file list is JSON");
    let title = list["files"]
        .as_array()
        .expect("the files")
        .iter()
        .find(|file| file["path"] == "game/fonts/Title.ttf")
        .expect("the file list names the font");
    assert_eq!(title["kind"], "font");
}

#[test]
fn the_loader_page_shows_the_name_and_the_controls_of_the_project_as_html_text() {
    let work = work_folder("loader_page");
    let project = work.join("game");
    copy_project_with_sdk("web_two_scenes", &project);
    let manifest = fs::read_to_string(project.join("phi.toml"))
        .expect("phi.toml")
        .replace("name = \"web_two_scenes\"", "name = \"Lamps & <Glooms>\"");
    let input = r#"
[input.actions]
light = [{ device = "key", code = "Space" }, { device = "gamepad", code = "South" }]

[input.axes.move_x]
positive = [{ device = "key", code = "D" }, { device = "key", code = "Right" }]
negative = [{ device = "key", code = "A" }, { device = "key", code = "Left" }]
gamepad_axis = "LeftStickX"
"#;
    fs::write(project.join("phi.toml"), manifest + input).expect("the project phi.toml");
    write_names(&project);
    let out = work.join("web");

    let output = build_web(&project, &out);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "stderr: {stderr}");

    let page = fs::read_to_string(out.join("index.html")).expect("index.html");
    for expected in [
        "<title>Lamps &amp; &lt;Glooms&gt;</title>",
        "<h1>Lamps &amp; &lt;Glooms&gt;</h1>",
        "<th scope=\"row\">Light</th><td>Space</td><td>South button</td>",
        "<th scope=\"row\">Move x</th><td>A, Left arrow, D, Right arrow</td><td>Left stick, left and right</td>",
    ] {
        assert!(
            page.contains(expected),
            "no {expected} in index.html:\n{page}"
        );
    }
    assert!(
        !page.contains("{{"),
        "a placeholder is left in index.html:\n{page}"
    );
}

#[test]
fn the_web_build_ships_each_non_hidden_asset_and_lists_its_size() {
    let folder = work_folder("assets");
    let project = folder.join("project");
    let out = folder.join("web");
    copy_fixture("web_two_scenes", &project);
    let files = [
        ("assets/sounds/step.wav", &[1, 2, 3][..]),
        ("assets/models/crate.bin", &[0, 255, 7, 8][..]),
        ("assets/.private", &[9][..]),
        ("assets/.cache/image.png", &[9][..]),
    ];
    for (path, data) in files {
        let file = project.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, data).unwrap();
    }
    write_names(&project);

    write_names(&project);
    let output = build_web(&project, &out);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let manifest: Value =
        serde_json::from_slice(&fs::read(out.join("files.json")).unwrap()).unwrap();
    let listed = manifest["files"].as_array().unwrap();
    for (path, data) in &files[..2] {
        let packaged = format!("game/{path}");
        assert_eq!(fs::read(out.join(&packaged)).unwrap(), *data);
        assert!(listed
            .iter()
            .any(|entry| entry["path"] == packaged && entry["size"] == data.len()));
    }
    for (path, _) in &files[2..] {
        assert!(!out.join("game").join(path).exists());
        assert!(!listed
            .iter()
            .any(|entry| entry["path"] == format!("game/{path}")));
    }
    assert!(String::from_utf8_lossy(&output.stdout).contains("Assets total"));
}

#[test]
fn the_web_build_identifies_scenes_even_in_the_asset_folder() {
    let folder = work_folder("scene_in_assets");
    let project = folder.join("project");
    let out = folder.join("web");
    copy_fixture("web_two_scenes", &project);
    fs::create_dir_all(project.join("assets")).unwrap();
    fs::rename(project.join("scenes"), project.join("assets/levels")).unwrap();
    let manifest = project.join("phi.toml");
    let text = fs::read_to_string(&manifest).unwrap();
    fs::write(
        &manifest,
        text.replace("scenes/main.scn", "assets/levels/main.scn"),
    )
    .unwrap();
    fs::write(project.join("assets/data.scn"), b"not a scene").unwrap();
    write_names(&project);

    let output = build_web(&project, &out);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let files: Value = serde_json::from_slice(&fs::read(out.join("files.json")).unwrap()).unwrap();
    let entries = files["files"].as_array().unwrap();
    let entry = |path: &str| entries.iter().find(|entry| entry["path"] == path).unwrap();
    assert_eq!(entry("game/assets/levels/main.scn")["kind"], "scene");
    assert_eq!(entry("game/prefabs/props/marker.pfb")["kind"], "prefab");
    assert!(entry("game/assets/data.scn")["kind"].is_null());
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
