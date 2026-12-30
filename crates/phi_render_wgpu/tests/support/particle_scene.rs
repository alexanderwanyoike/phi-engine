//! Frames of 3D particle effects after a fixed number of simulation steps.

use std::f32::consts::FRAC_PI_2;
use std::io::Cursor;
use std::time::Duration;

use image::{ImageFormat, Rgba, RgbaImage};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Color, Entity, Quat, Transform2D, Transform3D, Vec2, Vec3};
use phi_particles::ParticlesPlugin;
use phi_render::{AmbientOcclusion, FrameDesc};
use phi_scene::{
    AlphaMode, Camera2D, Camera3D, CameraClear, DirectionalLight, Environment, Image, LayerMask,
    Material3D, Mesh3D, MeshShape3D, ParticleEffect, Particles, RenderTextureId, RenderTextureSize,
    RenderTextures, ScenePlugin, Shape2D, Sprite2D, TextureCamera2D, TextureCamera3D, TextureLink,
    ViewLayer, ViewLayerNames, ViewLayerSelection,
};
use serde_json::{json, Value};

const SPARK: &str = "assets/images/spark.png";
const SMOKE: &str = "assets/images/smoke.png";
const CHECKER: &str = "assets/images/checker.png";
const CELLS: &str = "assets/images/cells.png";
/// The path of an image and the function that makes its PNG bytes.
type TestImage = (&'static str, fn() -> Vec<u8>);
/// The images that each scene loads.
const IMAGES: [TestImage; 4] = [
    (SPARK, spark_png),
    (SMOKE, smoke_png),
    (CHECKER, checker_png),
    (CELLS, cells_png),
];
pub const STEP: f32 = 1.0 / 64.0;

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
            clear: phi_scene::CameraClear::Color(Color::rgb(0.01, 0.01, 0.03)),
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

    /// Adds a texture camera at `camera` that draws only the portal layer, and a black screen
    /// at `screen` that shows its texture with an emissive material. The main camera draws only
    /// the default layer. Gives the portal layer.
    pub fn portal_view_3d(&mut self, camera: Vec3, screen: Vec3) -> ViewLayer {
        let (layer, portal_mask, default_mask, target) = self.portal_texture();
        let world = &mut self.app.world;
        world.get_resource_mut::<Camera3D>().unwrap().layers = default_mask;
        let entity = world.spawn();
        world.insert_component(entity, Transform3D::from_xyz(camera.x, camera.y, camera.z));
        world.insert_component(
            entity,
            TextureCamera3D {
                clear: CameraClear::Color(Color::BLACK),
                layers: portal_mask,
                ..TextureCamera3D::new(target)
            },
        );
        let screen = self.mesh(
            Transform3D::from_xyz(screen.x, screen.y, screen.z)
                .with_scale(Vec3::new(3.2, 1.8, 0.05)),
            MeshShape3D::Cube,
            Color::BLACK,
        );
        let material = &mut self
            .app
            .world
            .get_component_mut::<Mesh3D>(screen)
            .unwrap()
            .material;
        material.emissive = Color::WHITE;
        material.emissive_strength = 1.0;
        material.emissive_texture = Some(TextureLink::Render(target));
        layer
    }

    /// Adds a 2D texture camera at `camera` that draws only the portal layer, and a sprite at
    /// `screen` that shows its texture. Gives the portal layer.
    pub fn portal_view_2d(&mut self, camera: Vec2, screen: Vec2) -> ViewLayer {
        let (layer, portal_mask, _, target) = self.portal_texture();
        let world = &mut self.app.world;
        let entity = world.spawn();
        world.insert_component(entity, Transform2D::from_xy(camera.x, camera.y));
        world.insert_component(
            entity,
            TextureCamera2D {
                half_height: 1.5,
                clear: phi_scene::CameraClear::Color(Color::BLACK),
                layers: portal_mask,
                ..TextureCamera2D::new(target)
            },
        );
        let sprite = world.spawn();
        world.insert_component(
            sprite,
            Transform2D::from_xy(screen.x, screen.y).with_scale(3.2, 1.8),
        );
        world.insert_component(
            sprite,
            Sprite2D {
                image: Some(TextureLink::Render(target)),
                ..Default::default()
            },
        );
        layer
    }

    /// Adds the portal view layer and a render texture of 128 by 72 pixels. Gives the layer,
    /// the masks of the portal and default layers, and the texture.
    fn portal_texture(&mut self) -> (ViewLayer, LayerMask, LayerMask, RenderTextureId) {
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
        self.app.world.insert_resource(names);
        self.app.world.insert_resource(textures);
        (layer, portal_mask, default_mask, target)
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
    let layer = scene.portal_view_3d(Vec3::new(20.0, 0.7, 4.0), Vec3::new(0.0, 0.7, 0.0));
    let sparks = scene.effect(portal, Transform3D::from_xyz(19.0, 0.7, 0.0));
    scene.app.world.insert_component(sparks, layer);
    scene.effect(default, Transform3D::from_xyz(21.0, 0.7, 0.0));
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
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(Color::rgb(0.04, 0.05, 0.08), 1.0, Shape2D::Quad)
        },
    );
    scene.effect(behind, Transform2D::from_xy(-1.6, 0.0));
    let front = scene.effect(front, Transform2D::from_xy(1.2, 0.0).with_z(2.0));
    scene.app.world.insert_component(
        front,
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(Color::rgb(0.05, 0.04, 0.08), 1.0, Shape2D::Quad)
        },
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
    let layer = scene.portal_view_2d(Vec2::new(20.0, 0.0), Vec2::ZERO);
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

/// Puffs that rise for 2 s and play the 8 frames of the smoke flipbook once over their life.
fn smoke_column(speed: f32, size: [f32; 2]) -> Value {
    json!({ "emitters": [{
        "name": "smoke", "lifetime": 2, "rate": 10, "prewarm": 2, "speed": speed,
        "direction": [0, 1, 0], "spread_degrees": 15, "size": size,
        "image": SMOKE, "flipbook": { "columns": 4, "rows": 2 }, "blend": "alpha",
    }] })
}

/// A smoke column on the left whose puffs turn from warm to cool frames as they rise. On the
/// right, one still particle with a pixelated checker of 2 by 2 texels.
pub fn flipbook_smoke() -> FrameDesc {
    let smoke = "assets/effects/smoke.vfx";
    let checker = "assets/effects/checker.vfx";
    let mut scene = ParticleScene::new(&[
        (smoke, smoke_column(0.8, [0.7, 0.9])),
        (
            checker,
            json!({ "emitters": [{
                "name": "checker", "lifetime": 10, "bursts": [{ "time": 0, "count": 1 }],
                "size": 1.2, "image": CHECKER, "filter": "pixelated", "blend": "alpha",
            }] }),
        ),
    ]);
    scene.effect(smoke, Transform3D::from_xyz(-1.0, -0.1, 0.0));
    scene.effect(checker, Transform3D::from_xyz(1.2, 0.7, 0.0));
    scene.frame(1)
}

/// Sparks from a vertical line that all move along +x, with the given size and speed.
fn streaks(size: f32, speed: f32, half_height: f32) -> Value {
    json!({ "emitters": [{
        "name": "streaks", "lifetime": 10, "bursts": [{ "time": 0, "count": 6 }],
        "emission_shape": { "kind": "box", "extents": [0, half_height, 0] },
        "direction": [1, 0, 0], "speed": speed, "size": size, "color": ORANGE,
        "draw": { "kind": "velocity", "stretch": 0.15 }, "blend": "add",
    }] })
}

/// The steps of the streak cases, so the sparks move away from their line.
const STREAK_STEPS: u32 = 8;

/// Orange streaks on the left that move along +x. On the right, a cyan flat ring that lies on
/// the floor.
pub fn velocity_streaks() -> FrameDesc {
    let streak = "assets/effects/streaks.vfx";
    let ring = "assets/effects/ring.vfx";
    let mut scene = ParticleScene::new(&[
        (streak, streaks(0.1, 3.0, 0.5)),
        (
            ring,
            json!({ "emitters": [{
                "name": "ring", "lifetime": 10, "bursts": [{ "time": 0, "count": 1 }],
                "size": 1.4, "shape": "ring", "color": CYAN, "draw": { "kind": "flat" },
                "blend": "add",
            }] }),
        ),
    ]);
    scene.effect(streak, Transform3D::from_xyz(-1.9, 0.7, 0.0));
    scene.effect(
        ring,
        Transform3D::from_xyz(1.2, -0.1, 0.8).with_rotation(Quat::from_rotation_x(-FRAC_PI_2)),
    );
    scene.frame(STREAK_STEPS)
}

/// One still flat particle on the floor, with no bloom, so that Full and Basic give nearly the
/// same colours.
fn large_flat_particle(size: f32, z: f32, turn: f32, look: Value) -> FrameDesc {
    let effect = "assets/effects/flat.vfx";
    let mut emitter = json!({
        "name": "flat", "lifetime": 10, "bursts": [{ "time": 0, "count": 1 }],
        "size": size, "draw": { "kind": "flat" }, "blend": "alpha",
    });
    emitter
        .as_object_mut()
        .unwrap()
        .extend(look.as_object().unwrap().clone());
    let mut scene = ParticleScene::new(&[(effect, json!({ "emitters": [emitter] }))]);
    scene.effect(
        effect,
        Transform3D::from_xyz(0.0, -0.1, z).with_rotation(Quat::from_rotation_x(turn)),
    );
    let mut frame = scene.frame(1);
    frame.post.bloom_enabled = false;
    frame
}

/// A blue flat ring on the floor that goes from near the camera to far from it.
pub fn large_flat_ring() -> FrameDesc {
    let look = json!({ "shape": "ring", "color": [0.02, 0.3, 0.9, 1.0] });
    large_flat_particle(5.5, 0.5, -FRAC_PI_2, look)
}

/// A flat red and blue checker on the floor that starts in front of the camera and ends
/// behind it. The Y axis of the quad goes to the camera.
pub fn flat_quad_at_near_plane() -> FrameDesc {
    let look = json!({ "image": CHECKER, "filter": "pixelated" });
    large_flat_particle(8.0, 2.0, FRAC_PI_2, look)
}

/// One velocity spark with a high drag. After the steps of the streak cases its velocity is
/// so small that the square of its stretch axis is 0 in f32, so it draws as a billboard.
pub fn decayed_streak() -> FrameDesc {
    let streak = "assets/effects/decayed.vfx";
    let mut scene = ParticleScene::new(&[(
        streak,
        json!({ "emitters": [{
            "name": "decayed", "lifetime": 10, "bursts": [{ "time": 0, "count": 1 }],
            "direction": [1, 0, 0], "speed": 1, "drag": 440, "size": 0.4, "color": ORANGE,
            "draw": { "kind": "velocity", "stretch": 0.15 }, "blend": "add",
        }] }),
    )]);
    scene.effect(streak, Transform3D::from_xyz(0.0, 0.7, 0.0));
    scene.frame(STREAK_STEPS)
}

/// The colours of the cells of `cells_png`, frame by frame.
pub const CELL_COLORS: [[u8; 3]; 6] = [
    [255, 0, 0],
    [0, 255, 0],
    [0, 0, 255],
    [255, 255, 0],
    [0, 255, 255],
    [255, 0, 255],
];

/// The 2D x position of the particle that shows the given frame in `flipbook_cells`.
pub fn cell_x(frame: usize) -> f32 {
    -4.0 + 1.6 * frame as f32
}

/// In 2D, a row of six still particles that show the frames 0 to 5 of a flipbook of 3 columns
/// and 2 rows, from left to right.
pub fn flipbook_cells() -> FrameDesc {
    let paths: Vec<String> = (0..6)
        .map(|frame| format!("assets/effects/cell{frame}.vfx"))
        .collect();
    let effects: Vec<(&str, Value)> = paths
        .iter()
        .enumerate()
        .map(|(frame, path)| {
            let effect = json!({ "emitters": [{
                "name": "cell", "lifetime": 100, "bursts": [{ "time": 0, "count": 1 }],
                "size": 1.2, "image": CELLS, "filter": "pixelated", "blend": "alpha",
                "flipbook": { "columns": 3, "rows": 2, "start_frame": frame },
            }] });
            (path.as_str(), effect)
        })
        .collect();
    let mut scene = ParticleScene::new_2d(&effects);
    for (frame, path) in paths.iter().enumerate() {
        scene.effect(path, Transform2D::from_xy(cell_x(frame), 0.0));
    }
    scene.frame(1)
}

/// In 2D, orange streaks on the left that move along +x, and a smoke column on the right.
pub fn flipbook_and_streaks_2d() -> FrameDesc {
    let streak = "assets/effects/streaks.vfx";
    let smoke = "assets/effects/smoke.vfx";
    let mut scene = ParticleScene::new_2d(&[
        (streak, streaks(0.12, 6.0, 1.5)),
        (smoke, smoke_column(2.0, [1.0, 1.2])),
    ]);
    scene.effect(streak, Transform2D::from_xy(-4.0, 0.0));
    scene.effect(smoke, Transform2D::from_xy(2.5, -2.6));
    scene.frame(STREAK_STEPS)
}

/// A flipbook of 4 by 2 frames of 16 by 16 texels. Each frame is a soft disc that grows from
/// frame to frame. Frames 0 to 3 are warm and frames 4 to 7 are cool.
fn smoke_png() -> Vec<u8> {
    const COLORS: [[u8; 3]; 8] = [
        [255, 220, 120],
        [255, 160, 60],
        [240, 100, 40],
        [200, 60, 40],
        [90, 90, 150],
        [70, 90, 170],
        [60, 90, 200],
        [50, 80, 220],
    ];
    let cell = 16;
    let image = RgbaImage::from_fn(cell * 4, cell * 2, |x, y| {
        let frame = (y / cell * 4 + x / cell) as usize;
        let centre = (cell as f32 - 1.0) * 0.5;
        let (dx, dy) = ((x % cell) as f32 - centre, (y % cell) as f32 - centre);
        let radius = centre * (0.55 + 0.06 * frame as f32);
        let alpha = ((1.0 - (dx * dx + dy * dy).sqrt() / radius) * 2.0).clamp(0.0, 1.0);
        let [r, g, b] = COLORS[frame];
        Rgba([r, g, b, (alpha * 255.0).round() as u8])
    });
    png_bytes(&image)
}

/// A flipbook of 3 by 2 frames of one texel each, in the colours of `CELL_COLORS`.
fn cells_png() -> Vec<u8> {
    let image = RgbaImage::from_fn(3, 2, |x, y| {
        let [r, g, b] = CELL_COLORS[(y * 3 + x) as usize];
        Rgba([r, g, b, 255])
    });
    png_bytes(&image)
}

/// A red and blue checker of 2 by 2 texels.
fn checker_png() -> Vec<u8> {
    let image = RgbaImage::from_fn(2, 2, |x, y| {
        if (x + y) % 2 == 0 {
            Rgba([255, 0, 0, 255])
        } else {
            Rgba([0, 0, 255, 255])
        }
    });
    png_bytes(&image)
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

/// One still quad puff with `soft_distance`.
fn floor_puff(soft_distance: f32) -> Value {
    json!({ "emitters": [{
        "name": "puff", "lifetime": 10, "bursts": [{ "time": 0, "count": 1 }],
        "size": 1.6, "shape": "quad", "color": [0.5, 0.25, 0.08, 1], "blend": "alpha",
        "soft_distance": soft_distance,
    }] })
}

/// Two puffs that go through the floor: a hard one on the left and a soft one on the right.
pub fn soft_floor_puffs() -> FrameDesc {
    soft_floor_scene().frame(1)
}

/// The soft floor puffs with a cyan sprite over the left side of the soft puff. Standard draws
/// the sprite in the 2D pass after the soft pass.
pub fn soft_floor_puffs_with_sprite() -> FrameDesc {
    let mut scene = soft_floor_scene();
    let sprite = scene.app.world.spawn();
    scene.app.world.insert_component(
        sprite,
        Transform2D::from_xy(0.58, -0.42).with_scale(0.25, 0.25),
    );
    scene.app.world.insert_component(
        sprite,
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(Color::rgb(0.1, 0.9, 1.0), 1.0, Shape2D::Quad)
        },
    );
    scene.frame(1)
}

/// One soft puff in the sky with no mesh, so the frame has no opaque depth.
pub fn soft_puff_without_meshes() -> FrameDesc {
    let soft = "assets/effects/soft.vfx";
    let mut scene = ParticleScene::new(&[(soft, floor_puff(2.5))]);
    let meshes: Vec<Entity> = scene
        .app
        .world
        .query::<Mesh3D>()
        .into_iter()
        .map(|(entity, _)| entity)
        .collect();
    for mesh in meshes {
        scene.app.world.despawn(mesh);
    }
    scene.effect(soft, Transform3D::from_xyz(0.0, 0.8, 0.0));
    scene.frame(1)
}

fn soft_floor_scene() -> ParticleScene {
    let hard = "assets/effects/hard.vfx";
    let soft = "assets/effects/soft.vfx";
    let mut scene = ParticleScene::new(&[(hard, floor_puff(0.0)), (soft, floor_puff(2.5))]);
    scene.effect(hard, Transform3D::from_xyz(-1.0, 0.1, 0.0));
    scene.effect(soft, Transform3D::from_xyz(1.0, 0.1, 0.0));
    scene
}
