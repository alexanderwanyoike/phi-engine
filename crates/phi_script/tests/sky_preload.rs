//! `Assets.preload` holds the game until a sky material, its shader and its images are ready.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

use phi_asset::{AssetPath, AssetPlugin, AssetServer, FileReader, LoadState, ReadResult};
use phi_core::{App, PauseReason, Time, Transform2D};
use phi_scene::{
    GameMaterialLoader, GameShaderLoader, ImageLoader, ScriptAttachment, ScriptComponents,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

const FRAME: f32 = 1.0 / 60.0;
const MATERIAL: &str = "assets/materials/storm-sky.mat";
const SHADER: &str = "assets/shaders/storm-sky.wesl";
const IMAGE: &str = "assets/images/stars.png";

/// Reads the files of the project, but holds back each file in `blocked`.
struct Reader {
    files: BTreeMap<&'static str, Vec<u8>>,
    blocked: Rc<RefCell<Vec<&'static str>>>,
    pending: Vec<AssetPath>,
}

impl FileReader for Reader {
    fn start(&mut self, path: &AssetPath) {
        self.pending.push(path.clone());
    }

    fn poll(&mut self) -> Vec<ReadResult> {
        let blocked = self.blocked.borrow();
        let (held, read): (Vec<_>, Vec<_>) = self
            .pending
            .drain(..)
            .partition(|path| blocked.contains(&path.to_string().as_str()));
        self.pending = held;
        read.into_iter()
            .map(|path| {
                let bytes = self.files[path.to_string().as_str()].clone();
                (path, Ok(bytes))
            })
            .collect()
    }
}

fn png() -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 255, 255, 255]))
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    bytes
}

fn paused(app: &App) -> Option<PauseReason> {
    app.world.get_resource::<Time>().unwrap().paused
}

fn state(app: &App, path: &str) -> Option<LoadState> {
    let server = app.world.get_resource::<AssetServer>().unwrap();
    server.state(&AssetPath::new(path).unwrap()).cloned()
}

#[test]
fn sdk_preload_holds_a_sky_material_until_its_shader_and_image_are_ready() {
    let material = serde_json::json!({
        "kind": "sky", "shader": SHADER, "params": { "stars": IMAGE },
    });
    let shader = "import phi::sky::SkyInput;\nfn sky(input: SkyInput) -> vec3<f32> { return vec3<f32>(0.0); }\n";
    let blocked = Rc::new(RefCell::new(vec![SHADER, IMAGE]));
    let mut server = AssetServer::new(Reader {
        files: BTreeMap::from([
            (MATERIAL, material.to_string().into_bytes()),
            (SHADER, shader.as_bytes().to_vec()),
            (IMAGE, png()),
        ]),
        blocked: blocked.clone(),
        pending: Vec::new(),
    });
    server.add_loader(ImageLoader);
    server.add_loader(GameShaderLoader);
    server.add_loader(GameMaterialLoader);
    let entry = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/preload_sdk/index.ts");
    let mut app = App::new();
    app.insert_resource(server)
        .add_plugin(AssetPlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(entry)));
    let entity = app.world.spawn();
    app.world.insert_component(entity, Transform2D::default());
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: "SkyPreload".to_owned(),
            props: Default::default(),
        }]),
    );

    app.step_frames(2, FRAME);
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    assert_eq!(runtime.last_error(), None);
    assert_eq!(paused(&app), Some(PauseReason::Loading));

    blocked.borrow_mut().retain(|path| *path != SHADER);
    app.step_frames(2, FRAME);
    assert_eq!(state(&app, MATERIAL), Some(LoadState::Ready));
    assert_eq!(
        paused(&app),
        Some(PauseReason::Loading),
        "the image of the material is still loading"
    );

    blocked.borrow_mut().clear();
    app.step_frames(2, FRAME);
    assert_eq!(state(&app, IMAGE), Some(LoadState::Ready));
    assert_eq!(paused(&app), None);
}
