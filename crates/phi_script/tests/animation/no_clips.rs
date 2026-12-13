use super::{glb, no_errors, place_model, script_path, skin, start_app_with_reader, MODEL};
use phi_asset::{AssetPath, AssetServer};
use phi_core::{App, Entity, Transform3D};
use phi_scene::{apply_scene_command, PlayAnimationArgs, SceneCommand};

fn model_without_clips(component: Option<&str>) -> (App, Entity, Entity) {
    let (mut app, actor, reader) = start_app_with_reader(component, script_path());
    let (file, bytes) = skin::skinned_mesh();
    reader.insert(MODEL, glb::glb(file, bytes)).unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(AssetPath::new(MODEL).unwrap().file());
    server.poll();
    let root = place_model(&mut app, actor);
    (app, actor, root)
}

#[test]
fn native_play_of_a_model_without_clips_gives_the_source_file_hint() {
    let (mut app, _, root) = model_without_clips(None);
    let error = apply_scene_command(
        &mut app.world,
        SceneCommand::PlayAnimation(PlayAnimationArgs {
            id: root.to_u64(),
            clip: "Run".to_owned(),
            from: None,
            crossfade: 0.0,
            speed: 1.0,
            looped: false,
            time: None,
            layer: None,
        }),
    )
    .unwrap_err()
    .to_string();
    assert_eq!(error, format!("Animator.play found no clip Run in {MODEL}. The file has no clips. Load a clip file and use from, such as {{ from: 'assets/models/moves.glb' }}."));
}

#[test]
fn sdk_play_of_a_model_without_clips_gives_the_source_file_hint() {
    let (mut app, actor, _) = model_without_clips(Some("NoClips"));
    app.tick(0.0);
    no_errors(&app);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        11.0
    );
}
