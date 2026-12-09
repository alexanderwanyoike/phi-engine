use super::*;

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
