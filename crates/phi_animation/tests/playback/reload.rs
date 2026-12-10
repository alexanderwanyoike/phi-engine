use super::*;
use phi_asset::{AssetPath, AssetServer};
use support::model_glb;

#[test]
fn a_reloaded_clip_keeps_its_time_limited_to_the_new_length() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.8),
            speed: 0.0,
            ..fixture.args("Move")
        })
        .unwrap();
    fixture.reader.insert(MODEL, model_glb(0.5)).unwrap();
    let path = AssetPath::new(MODEL).unwrap();
    let server = fixture.app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.poll();
    fixture.app.tick(1.0 / 60.0);
    let state = fixture.state();
    assert_eq!(state.length, 0.5);
    assert_eq!(state.time, 0.5);
    assert!(state.finished);
    assert_position(fixture.pose().position, Vec3::new(2.0, 1.0, 0.0));
}

#[test]
fn playing_a_renamed_clip_after_reload_starts_the_new_name() {
    let mut fixture = Fixture::new();
    fixture
        .play(PlayAnimationArgs {
            time: Some(0.6),
            ..fixture.args("Move")
        })
        .unwrap();
    fixture
        .reader
        .insert(MODEL, support::model_glb_named(1.0, "Walk"))
        .unwrap();
    let path = AssetPath::new(MODEL).unwrap();
    let server = fixture.app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.poll();
    let state = fixture.play(fixture.args("Walk")).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Walk"));
    assert_eq!(state.time, 0.0);
    write_poses(&mut fixture.app.world).unwrap();
    assert_eq!(fixture.pose().position, Vec3::Y);
}

#[test]
fn replay_validates_the_binding_after_the_clip_tracks_reload() {
    let mut fixture = Fixture::new();
    fixture.play(external_args(&fixture, MOVES)).unwrap();
    fixture.app.tick(1.0 / 60.0);
    let before = fixture.state();
    fixture
        .reader
        .insert(MOVES, support::external_glb(true))
        .unwrap();
    let path = AssetPath::new(MOVES).unwrap();
    let server = fixture.app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.poll();
    let error = fixture
        .play(external_args(&fixture, MOVES))
        .unwrap_err()
        .to_string();
    assert!(error.contains("no track"), "{error}");
    assert_eq!(fixture.state(), before);
}
