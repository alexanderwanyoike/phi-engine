use super::support::{animation, assert_position, glb, play_args, skin, spawn, Fixture, MODEL};
use phi_asset::AssetServer;
use phi_core::{Transform3D, Vec3};
use phi_scene::{AnimationTarget, Model, ModelPath, PlayAnimationArgs, RenderPose3D};
use std::io::{self, Write};
use std::sync::{Arc, Mutex};

fn broken_rotation() -> Vec<u8> {
    let (mut root, mut bin) = skin::skinned_mesh();
    let clip = animation::add_animation(&mut root, Some("Broken"));
    animation::add_track(
        &mut root,
        &mut bin,
        clip,
        animation::Track {
            node: 1,
            property: "rotation",
            interpolation: "CUBICSPLINE",
            times: &[0.0, 1.0],
            values: &[
                [0.0; 4],
                [0.0, 0.0, 0.0, 1.0],
                [0.0; 4],
                [0.0; 4],
                [0.0, 0.0, 0.0, -1.0],
                [0.0; 4],
            ],
        },
    );
    animation::add_track(
        &mut root,
        &mut bin,
        clip,
        animation::Track {
            node: 3,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[0.0; 3], [2.0; 3]],
        },
    );
    glb::glb(root, bin)
}

struct Log(Arc<Mutex<Vec<u8>>>);

impl Write for Log {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(data)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn failed_animation_keeps_its_pose_and_other_animators_continue() {
    const BROKEN: &str = "assets/models/broken-rotation.glb";
    let mut fixture = Fixture::new();
    fixture.reader.insert(BROKEN, broken_rotation()).unwrap();
    let server = fixture.app.world.get_resource_mut::<AssetServer>().unwrap();
    server.load::<Model>(BROKEN).unwrap();
    server.poll();
    let broken = spawn(&mut fixture.app.world, MODEL);
    let rest: Vec<_> = fixture
        .app
        .world
        .query::<AnimationTarget>()
        .into_iter()
        .filter(|(_, target)| target.animator == broken)
        .map(|(entity, target)| (entity, target.rest))
        .collect();

    fixture.play(fixture.args("Move")).unwrap();
    fixture
        .play(PlayAnimationArgs {
            from: Some(ModelPath::new(BROKEN).unwrap()),
            speed: 0.0,
            time: Some(0.5),
            ..play_args(broken, "Broken")
        })
        .unwrap();
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        fixture.app.step_frames(15, 1.0 / 60.0);
    });
    assert_position(fixture.pose().position, Vec3::new(0.5, 1.0, 0.0));
    let rendered = fixture
        .app
        .world
        .get_component::<RenderPose3D>(fixture.tip)
        .unwrap();
    assert_position(rendered.0.position, Vec3::new(2.0 * 14.0 / 60.0, 1.0, 0.0));
    for (entity, pose) in rest {
        assert_eq!(
            fixture.app.world.get_component::<Transform3D>(entity),
            Some(&pose)
        );
        assert!(fixture
            .app
            .world
            .get_component::<RenderPose3D>(entity)
            .is_none());
    }
    let log = String::from_utf8(buffer.lock().unwrap().clone()).unwrap();
    assert_eq!(
        log.matches("cannot sample animation pose").count(),
        1,
        "{log}"
    );
    assert!(log.contains("Broken"), "{log}");
}

#[test]
fn exact_pose_errors_follow_animator_id_order() {
    const BROKEN: &str = "assets/models/broken-rotation.glb";
    let mut fixture = Fixture::new();
    fixture.reader.insert(BROKEN, broken_rotation()).unwrap();
    let server = fixture.app.world.get_resource_mut::<AssetServer>().unwrap();
    server.load::<Model>(BROKEN).unwrap();
    server.poll();
    let first = fixture.root;
    let second = spawn(&mut fixture.app.world, MODEL);
    for root in [first, second] {
        fixture
            .play(PlayAnimationArgs {
                from: Some(ModelPath::new(BROKEN).unwrap()),
                speed: 0.0,
                time: Some(0.5),
                ..play_args(root, "Broken")
            })
            .unwrap();
    }
    for _ in 0..16 {
        let error = phi_animation::write_poses(&mut fixture.app.world).unwrap_err();
        assert_eq!(error.animator, first);
    }
    let error = phi_animation::write_pose_for(&mut fixture.app.world, second).unwrap_err();
    assert_eq!(error.animator, second);
}
