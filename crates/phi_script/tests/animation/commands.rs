use super::*;

#[test]
fn malformed_animation_commands_do_not_stop_the_rest_of_the_step() {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("animation_commands");
    std::fs::create_dir_all(&folder).unwrap();
    let entry = folder.join("index.js");
    std::fs::write(&entry, r#"globalThis.__phiProtocolVersion = 39;
let started = false;
globalThis.__phiStep = (json) => {
  if (started) return '[]';
  started = true;
  const payload = JSON.parse(json);
  const entity = payload.new_entities.find(e => e.name === 'body');
  if (!entity || entity.animator?.model !== 'assets/models/strip.glb' || entity.animator?.clip !== null) {
    throw new Error('the model/animator wire state is missing');
  }
  const play = { op: 'play_animation', id: entity.id, clip: 'Run', from: null, crossfade: 0, speed: 1, loop: true, time: null };
  return JSON.stringify([
    {...play, clip: 'Missing'},
    {...play, from: 'assets/images/wrong.png'},
    {...play, speed: -1},
    {...play, speed: 'fast'},
    {...play, extra: 123},
    play,
    {op: 'spawn', local_id: -1, name: 'still running'}
  ]);
};"#).unwrap();
    let (mut app, actor) = start_app(None, entry);
    let root = place_model(&mut app, actor);
    app.tick(0.0);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert!(runtime.first_error().unwrap().contains("no clip Missing"));
    assert!(runtime
        .last_error()
        .unwrap()
        .contains("invalid play_animation command"));
    let state = animator_state(&app.world, root.to_u64()).unwrap();
    assert_eq!(state.clip.as_deref(), Some("Run"));
    assert!(state.looped);
    named(&app, "still running");
}

#[test]
fn a_failed_phase_does_not_replay_animation_commands_and_resyncs_the_object() {
    let (mut app, actor, root) = start("FailedPlay");
    app.tick(0.0);
    assert!(app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .first_error()
        .unwrap()
        .contains("intentionally failed phase"));
    assert!(animator_state(&app.world, root.to_u64())
        .unwrap()
        .clip
        .is_none());
    app.tick(0.0);
    assert_eq!(
        app.world
            .get_component::<Transform3D>(actor)
            .unwrap()
            .position
            .x,
        7.0
    );
    assert!(animator_state(&app.world, root.to_u64())
        .unwrap()
        .clip
        .is_none());
}
