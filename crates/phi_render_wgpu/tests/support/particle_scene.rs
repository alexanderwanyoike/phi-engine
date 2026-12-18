//! Frames of 3D particle effects after a fixed number of simulation steps.

use std::io::Cursor;
use std::time::Duration;

use image::{ImageFormat, Rgba, RgbaImage};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Color, Entity, Transform2D, Transform3D, Vec3};
use phi_particles::ParticlesPlugin;
use phi_render::{AmbientOcclusion, FrameDesc};
use phi_scene::{
    AlphaMode, Camera2D, Camera3D, CameraClear, DirectionalLight, Environment, Image, Material3D,
    Mesh3D, MeshShape3D, ParticleEffect, Particles, RenderTextureSize, RenderTextures, ScenePlugin,
    Shape2D, Sprite2D, TextureCamera2D, TextureCamera3D, TextureLink, ViewLayerNames,
    ViewLayerSelection,
};
use serde_json::{json, Value};

const SPARK: &str = "assets/images/spark.png";
/// The images that each scene loads, with the function that makes each one.
const IMAGES: [(&str, fn() -> Vec<u8>); 1] = [(SPARK, spark_png)];
const STEP: f32 = 1.0 / 64.0;

/// An app that loads the given effect files and the test images.
pub struct ParticleScene {
    pub app: App,
}

impl ParticleScene {
    /// A 3D scene with a camera, a sun, a dark sky and a floor.
    pub fn new(effects: &[(&str, Value)]) -> Self {
        let mut scene = Self::new_2d(effects);
        let world = &mut scene.app.world;
        world.insert_resource(Camera3D {
            position: Vec3::new(0.0, 1.0, 5.0),
            target: Vec3::new(0.0, 0.6, 0.0),
            fov_y_degrees: 50.0,
            ..Default::default()
        });
        world.insert_resource(DirectionalLight {
            direction: Vec3::new(-0.3, -1.0, -0.4),
            intensity: 1.0,
            ..Default::default()
        });
        world.insert_resource(Environment {
            sky_zenith: Color::rgb(0.01, 0.01, 0.03),
            sky_horizon: Color::rgb(0.03, 0.02, 0.05),
            sky_horizon_glow: Color::BLACK,
            sky_ambient: Color::rgb(0.05, 0.05, 0.07),
            ground_ambient: Color::rgb(0.02, 0.02, 0.03),
            ..Default::default()
        });
        scene.mesh(
            Transform3D::from_xyz(0.0, -0.2, 0.0).with_uniform_scale(12.0),
            MeshShape3D::Plane,
            Color::rgb(0.12, 0.13, 0.16),
        );
        scene
    }

    /// A scene with no 3D content and a 2D camera that shows 3 units above and below its
    /// centre.
    pub fn new_2d(effects: &[(&str, Value)]) -> Self {
        let reader = MemoryReader::default();
        for (path, png) in IMAGES {
            reader.insert(path, png()).unwrap();
        }
        for (path, effect) in effects {
            reader
                .insert(path, effect.to_string().into_bytes())
                .unwrap();
        }
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(ScenePlugin)
            .add_plugin(ParticlesPlugin);
        app.world.insert_resource(Camera2D {
            half_height: 3.0,
            clear_color: Color::rgb(0.01, 0.01, 0.03),
            ..Default::default()
        });
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        for (path, _) in IMAGES {
            server.load::<Image>(path).unwrap();
        }
        let paths: Vec<AssetPath> = effects
            .iter()
            .map(|(path, _)| {
                server.load::<ParticleEffect>(path).unwrap();
                AssetPath::new(path).unwrap()
            })
            .chain(IMAGES.map(|(path, _)| AssetPath::new(path).unwrap()))
            .collect();
        server.wait_ready(&paths, Duration::from_secs(5)).unwrap();
        Self { app }
    }

    /// Adds an entity that plays the effect at the given place with seed 7. The place is a
    /// `Transform3D` or a `Transform2D`.
    pub fn effect<T: 'static>(&mut self, path: &str, transform: T) -> Entity {
        let server = self.app.world.get_resource_mut::<AssetServer>().unwrap();
        let mut particles = Particles::new(server.load::<ParticleEffect>(path).unwrap());
        particles.seed = Some(7);
        let entity = self.app.world.spawn();
        self.app.world.insert_component(entity, transform);
        self.app.world.insert_component(entity, particles);
        entity
    }

    pub fn mesh(&mut self, transform: Transform3D, shape: MeshShape3D, color: Color) -> Entity {
        let entity = self.app.world.spawn();
        self.app.world.insert_component(entity, transform);
        self.app
            .world
            .insert_component(entity, Mesh3D::new(shape, Material3D::pbr(color, 0.0, 0.8)));
        entity
    }

    /// The frame after `steps` simulation steps of 1/64 s.
    pub fn frame(mut self, steps: u32) -> FrameDesc {
        self.app.step_frames(steps, STEP);
        let mut frame = FrameDesc::extract(&self.app.world);
        frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
        frame
    }
}

/// An effect with one emitter of 12 sparks on a ring, with the given look fields. The sparks are
/// additive unless the look fields give another blend.
fn ring(look: Value, color: [f32; 4]) -> Value {
    let mut emitter = json!({
        "name": "sparks", "lifetime": 10, "bursts": [{ "time": 0, "count": 12 }],
        "emission_shape": { "kind": "ring", "radius": 0.8, "thickness": 0.2 },
        "size": [0.3, 0.45], "rotation_degrees": [0, 90], "color": color,
        "blend": "add",
    });
    emitter
        .as_object_mut()
        .unwrap()
        .extend(look.as_object().unwrap().clone());
    json!({ "emitters": [emitter] })
}

pub const ORANGE: [f32; 4] = [4.0, 1.6, 0.4, 1.0];
pub const CYAN: [f32; 4] = [0.4, 1.6, 4.0, 1.0];
/// An orange in the 0 to 1 range, so that alpha blending and not bloom gives the image.
pub const SMOKE_ORANGE: [f32; 4] = [1.0, 0.45, 0.08, 1.0];

/// Additive sparks on two rings: shapes on the left and images on the right. The colours are
/// above 1, so Full gives them bloom.
pub fn ring_sparks() -> FrameDesc {
    let shapes = "assets/effects/shapes.vfx";
    let images = "assets/effects/images.vfx";
    let mut scene = ParticleScene::new(&[
        (shapes, ring(json!({ "shape": "diamond" }), ORANGE)),
        (images, ring(json!({ "image": SPARK }), CYAN)),
    ]);
    scene.effect(shapes, Transform3D::from_xyz(-1.2, 0.7, 0.0));
    scene.effect(images, Transform3D::from_xyz(1.2, 0.7, 0.0));
    scene.frame(1)
}

/// Cyan sparks behind an opaque wall, half of them past its right edge, and orange sparks in
/// front of it.
pub fn wall_sparks() -> FrameDesc {
    let behind = "assets/effects/behind.vfx";
    let front = "assets/effects/front.vfx";
    let mut scene = ParticleScene::new(&[
        (behind, ring(json!({ "shape": "circle" }), CYAN)),
        (front, ring(json!({ "shape": "circle" }), ORANGE)),
    ]);
    scene.mesh(
        Transform3D::from_xyz(0.0, 0.7, 0.0).with_scale(Vec3::new(3.0, 2.4, 0.2)),
        MeshShape3D::Cube,
        Color::rgb(0.3, 0.3, 0.32),
    );
    scene.effect(behind, Transform3D::from_xyz(1.5, 0.7, -1.0));
    scene.effect(
        front,
        Transform3D::from_xyz(0.0, 0.7, 1.0).with_uniform_scale(0.6),
    );
    scene.frame(1)
}

/// Alpha sparks on the left behind a blue glass pane, and alpha sparks on the right in front of
/// it. The glass is a transparent mesh, so the order of the draws gives the colours.
pub fn glass_sparks() -> FrameDesc {
    let behind = "assets/effects/behind.vfx";
    let front = "assets/effects/front.vfx";
    let alpha = json!({ "shape": "circle", "blend": "alpha" });
    let mut scene = ParticleScene::new(&[
        (behind, ring(alpha.clone(), SMOKE_ORANGE)),
        (front, ring(alpha, SMOKE_ORANGE)),
    ]);
    let blue = Color::rgba(0.15, 0.35, 1.0, 0.55);
    let glass = scene.mesh(
        Transform3D::from_xyz(0.0, 0.7, 0.0).with_scale(Vec3::new(5.0, 2.4, 0.05)),
        MeshShape3D::Cube,
        blue,
    );
    let mesh = scene.app.world.get_component_mut::<Mesh3D>(glass).unwrap();
    mesh.material.alpha_mode = AlphaMode::Blend;
    mesh.material.emissive = blue;
    mesh.material.emissive_strength = 0.6;
    scene.effect(behind, Transform3D::from_xyz(-1.2, 0.7, -1.0));
    scene.effect(
        front,
        Transform3D::from_xyz(1.0, 0.7, 1.0).with_uniform_scale(0.6),
    );
    scene.frame(1)
}

/// Orange sparks on the default layer and cyan sparks on the portal layer. The camera draws
/// only the default layer.
pub fn layer_sparks() -> FrameDesc {
    let default = "assets/effects/default.vfx";
    let portal = "assets/effects/portal.vfx";
    let mut scene = ParticleScene::new(&[
        (default, ring(json!({ "shape": "circle" }), ORANGE)),
        (portal, ring(json!({ "shape": "circle" }), CYAN)),
    ]);
    let names = ViewLayerNames::new(vec!["portal".to_owned()]).unwrap();
    let world = &mut scene.app.world;
    world.get_resource_mut::<Camera3D>().unwrap().layers = names
        .mask(&ViewLayerSelection::Names(vec!["default".to_owned()]))
        .unwrap();
    let layer = names.layer("portal").unwrap();
    world.insert_resource(names);
    scene.effect(default, Transform3D::from_xyz(-1.2, 0.7, 0.0));
    let entity = scene.effect(portal, Transform3D::from_xyz(1.2, 0.7, 0.0));
    scene.app.world.insert_component(entity, layer);
    scene.frame(1)
}

/// A texture camera far to the right of the main view sees cyan sparks on the portal layer and
/// orange sparks on the default layer. It draws only the portal layer. A screen in the main
/// view shows its texture.
pub fn texture_view_sparks() -> FrameDesc {
    let portal = "assets/effects/portal.vfx";
    let default = "assets/effects/default.vfx";
    let mut scene = ParticleScene::new(&[
        (portal, ring(json!({ "shape": "circle" }), CYAN)),
        (default, ring(json!({ "shape": "circle" }), ORANGE)),
    ]);
    let names = ViewLayerNames::new(vec!["portal".to_owned()]).unwrap();
    let mask = |name: &str| {
        names
            .mask(&ViewLayerSelection::Names(vec![name.to_owned()]))
            .unwrap()
    };
    let (portal_mask, default_mask) = (mask("portal"), mask("default"));
    let layer = names.layer("portal").unwrap();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(128, 72))].into())
            .unwrap();
    let target = textures.get("view").unwrap().0;
    let world = &mut scene.app.world;
    world.insert_resource(names);
    world.insert_resource(textures);
    world.get_resource_mut::<Camera3D>().unwrap().layers = default_mask;
    let camera = world.spawn();
    world.insert_component(camera, Transform3D::from_xyz(20.0, 0.7, 4.0));
    world.insert_component(
        camera,
        TextureCamera3D {
            clear: CameraClear::Color(Color::BLACK),
            layers: portal_mask,
            ..TextureCamera3D::new(target)
        },
    );
    let sparks = scene.effect(portal, Transform3D::from_xyz(19.0, 0.7, 0.0));
    scene.app.world.insert_component(sparks, layer);
    scene.effect(default, Transform3D::from_xyz(21.0, 0.7, 0.0));
    let screen = scene.mesh(
        Transform3D::from_xyz(0.0, 0.7, 0.0).with_scale(Vec3::new(3.2, 1.8, 0.05)),
        MeshShape3D::Cube,
        Color::BLACK,
    );
    let material = &mut scene
        .app
        .world
        .get_component_mut::<Mesh3D>(screen)
        .unwrap()
        .material;
    material.emissive = Color::WHITE;
    material.emissive_strength = 1.0;
    material.emissive_texture = Some(TextureLink::Render(target));
    scene.frame(1)
}

/// A dark square sprite at z 1 in the centre. Orange sparks at z 0 on the left go behind it,
/// and cyan sparks at z 2 on the right draw over it. The cyan entity also has a dark sprite
/// under all its sparks, so they show only if they draw over the sprite of their own entity.
/// All sparks are additive. At the top right,
/// one alpha emitter has an old red quad under a new green quad at the same place.
pub fn sprite_sparks() -> FrameDesc {
    let behind = "assets/effects/behind.vfx";
    let front = "assets/effects/front.vfx";
    let layers = "assets/effects/layers.vfx";
    let mut scene = ParticleScene::new_2d(&[
        (behind, ring(json!({ "shape": "circle" }), ORANGE)),
        (front, ring(json!({ "shape": "circle" }), CYAN)),
        (layers, new_over_old()),
    ]);
    let square = scene.app.world.spawn();
    scene.app.world.insert_component(
        square,
        Transform2D::from_xy(0.0, 0.0)
            .with_scale(1.6, 1.6)
            .with_z(1.0),
    );
    scene.app.world.insert_component(
        square,
        Sprite2D::neon(Color::rgb(0.04, 0.05, 0.08), 1.0, Shape2D::Quad),
    );
    scene.effect(behind, Transform2D::from_xy(-1.6, 0.0));
    let front = scene.effect(front, Transform2D::from_xy(1.2, 0.0).with_z(2.0));
    scene.app.world.insert_component(
        front,
        Sprite2D::neon(Color::rgb(0.05, 0.04, 0.08), 1.0, Shape2D::Quad),
    );
    scene.effect(layers, Transform2D::from_xy(3.6, 1.8));
    scene.frame(NEW_OVER_OLD_STEPS)
}

/// A 2D texture camera far to the right of the main view sees cyan sparks on the portal layer
/// and orange sparks on the default layer. It draws only the portal layer. A sprite in the main
/// view shows its texture.
pub fn texture_view_2d_sparks() -> FrameDesc {
    let portal = "assets/effects/portal.vfx";
    let default = "assets/effects/default.vfx";
    let mut scene = ParticleScene::new_2d(&[
        (portal, ring(json!({ "shape": "circle" }), CYAN)),
        (default, ring(json!({ "shape": "circle" }), ORANGE)),
    ]);
    let names = ViewLayerNames::new(vec!["portal".to_owned()]).unwrap();
    let portal_mask = names
        .mask(&ViewLayerSelection::Names(vec!["portal".to_owned()]))
        .unwrap();
    let layer = names.layer("portal").unwrap();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(128, 72))].into())
            .unwrap();
    let target = textures.get("view").unwrap().0;
    let world = &mut scene.app.world;
    world.insert_resource(names);
    world.insert_resource(textures);
    let camera = world.spawn();
    world.insert_component(camera, Transform2D::from_xy(20.0, 0.0));
    world.insert_component(
        camera,
        TextureCamera2D {
            half_height: 1.5,
            clear_color: Color::BLACK,
            layers: portal_mask,
            ..TextureCamera2D::new(target)
        },
    );
    let screen = world.spawn();
    world.insert_component(screen, Transform2D::from_xy(0.0, 0.0).with_scale(3.2, 1.8));
    world.insert_component(
        screen,
        Sprite2D {
            image: Some(TextureLink::Render(target)),
            ..Default::default()
        },
    );
    let sparks = scene.effect(portal, Transform2D::from_xy(19.4, 0.0));
    scene.app.world.insert_component(sparks, layer);
    scene.effect(default, Transform2D::from_xy(20.6, 0.0));
    scene.frame(1)
}

/// The steps after the second burst of `new_over_old`, so the first quad is red and the second
/// is still green.
const NEW_OVER_OLD_STEPS: u32 = 20;

/// Two alpha quads at one place, one at the start and one after 0.3 seconds. The colour goes
/// from green to red in the first 0.2 seconds.
fn new_over_old() -> Value {
    json!({ "emitters": [{
        "name": "layers", "lifetime": 10,
        "bursts": [{ "time": 0, "count": 1 }, { "time": 0.3, "count": 1 }],
        "size": 1.2, "shape": "quad", "blend": "alpha",
        "color": [[0, [0.1, 1.0, 0.1, 1]], [0.02, [1.0, 0.1, 0.1, 1]]],
    }] })
}

/// The fog colour of `fog_sparks`.
pub const FOG: Color = Color::rgba(0.3, 0.28, 0.35, 1.0);

/// Near the camera, alpha sparks on the left and additive sparks on the right. Far from the
/// camera and higher in the image, the same two effects at a larger scale. The scene has a
/// dense fog.
pub fn fog_sparks() -> FrameDesc {
    let alpha = "assets/effects/alpha.vfx";
    let add = "assets/effects/add.vfx";
    let mut scene = ParticleScene::new(&[
        (
            alpha,
            ring(json!({ "shape": "circle", "blend": "alpha" }), SMOKE_ORANGE),
        ),
        (add, ring(json!({ "shape": "circle" }), CYAN)),
    ]);
    let environment = scene.app.world.get_resource_mut::<Environment>().unwrap();
    environment.fog_color = FOG;
    environment.fog_density = 0.15;
    let near = |x| Transform3D::from_xyz(x, 0.3, 2.5).with_uniform_scale(0.5);
    let far = |x| Transform3D::from_xyz(x, 10.0, -30.0).with_uniform_scale(3.0);
    scene.effect(alpha, near(-0.8));
    scene.effect(add, near(0.8));
    scene.effect(alpha, far(-10.0));
    scene.effect(add, far(10.0));
    scene.frame(1)
}

/// A white star with a soft edge on a clear background.
fn spark_png() -> Vec<u8> {
    let size = 32;
    let image = RgbaImage::from_fn(size, size, |x, y| {
        let centre = (size as f32 - 1.0) * 0.5;
        let (dx, dy) = ((x as f32 - centre) / centre, (y as f32 - centre) / centre);
        let star = (1.0 - (dx.abs() * dy.abs()).sqrt() * 4.0).max(0.0);
        let round = (1.0 - (dx * dx + dy * dy).sqrt()).max(0.0);
        let alpha = (star * round * 2.0).min(1.0);
        Rgba([255, 255, 255, (alpha * 255.0).round() as u8])
    });
    png_bytes(&image)
}

fn png_bytes(image: &RgbaImage) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}
