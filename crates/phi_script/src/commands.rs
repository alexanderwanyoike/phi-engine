use std::collections::HashMap;

use phi_audio::{PlaySoundEvent, SoundEffect};
use phi_core::{Color, Entity, Name, Tag, Transform2D, Vec2, World};
use phi_scene::{
    Camera2D, HudBar, HudOverlay, PostProcessPatch, SceneCommand, Shape2D, Sprite2D,
    apply_scene_command,
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ScriptHudBar {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub fill: f32,
    pub color: [f32; 4],
    #[serde(default = "default_hud_bg")]
    pub bg_color: [f32; 4],
}

fn default_hud_bg() -> [f32; 4] {
    [0.05, 0.06, 0.12, 0.78]
}

fn one() -> f32 {
    1.0
}

fn white() -> [f32; 4] {
    [1.0, 1.0, 1.0, 1.0]
}

/// Batched commands emitted by a single TypeScript frame tick and executed natively in Rust.
#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum ScriptCmd {
    Spawn {
        handle: u64,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        tag: Option<String>,
        x: f32,
        y: f32,
        #[serde(default)]
        z: f32,
        #[serde(default)]
        rotation: f32,
        #[serde(default = "one")]
        scale_x: f32,
        #[serde(default = "one")]
        scale_y: f32,
        #[serde(default = "white")]
        color: [f32; 4],
        #[serde(default = "one")]
        emissive: f32,
        #[serde(default)]
        shape: Shape2D,
    },
    Despawn {
        handle: u64,
    },
    SetTransform {
        handle: u64,
        x: f32,
        y: f32,
        #[serde(default)]
        rotation: Option<f32>,
        #[serde(default)]
        scale_x: Option<f32>,
        #[serde(default)]
        scale_y: Option<f32>,
        #[serde(default)]
        z: Option<f32>,
    },
    SetColor {
        handle: u64,
        color: [f32; 4],
        #[serde(default)]
        emissive: Option<f32>,
    },
    SetCamera {
        x: f32,
        y: f32,
        #[serde(default)]
        half_height: Option<f32>,
    },
    SetPostProcess {
        #[serde(default)]
        bloom_intensity: Option<f32>,
        #[serde(default)]
        saturation: Option<f32>,
        #[serde(default)]
        exposure: Option<f32>,
    },
    SetHud {
        bars: Vec<ScriptHudBar>,
        #[serde(default)]
        status_title: Option<String>,
    },
    PlaySound {
        sound: String,
    },
    Log {
        message: String,
    },
}

pub fn apply_script_commands(
    handles: &mut HashMap<u64, Entity>,
    world: &mut World,
    cmds: Vec<ScriptCmd>,
) {
    for cmd in cmds {
        match cmd {
            ScriptCmd::Spawn {
                handle,
                name,
                tag,
                x,
                y,
                z,
                rotation,
                scale_x,
                scale_y,
                color,
                emissive,
                shape,
            } => {
                let entity = world.spawn();
                if let Some(n) = name {
                    world.insert_component(entity, Name(n));
                }
                if let Some(t) = tag {
                    world.insert_component(entity, Tag(t));
                }
                world.insert_component(
                    entity,
                    Transform2D {
                        position: Vec2::new(x, y),
                        rotation,
                        scale: Vec2::new(scale_x, scale_y),
                        z,
                    },
                );
                world.insert_component(
                    entity,
                    Sprite2D {
                        color: Color::rgba(color[0], color[1], color[2], color[3]),
                        emissive,
                        shape,
                        visible: true,
                    },
                );
                handles.insert(handle, entity);
            }
            ScriptCmd::Despawn { handle } => {
                if let Some(entity) = handles.remove(&handle) {
                    world.despawn(entity);
                }
            }
            ScriptCmd::SetTransform {
                handle,
                x,
                y,
                rotation,
                scale_x,
                scale_y,
                z,
            } => {
                if let Some(&entity) = handles.get(&handle) {
                    if let Some(tr) = world.get_component_mut::<Transform2D>(entity) {
                        tr.position = Vec2::new(x, y);
                        if let Some(r) = rotation {
                            tr.rotation = r;
                        }
                        if let Some(sx) = scale_x {
                            tr.scale.x = sx;
                        }
                        if let Some(sy) = scale_y {
                            tr.scale.y = sy;
                        }
                        if let Some(zv) = z {
                            tr.z = zv;
                        }
                    }
                }
            }
            ScriptCmd::SetColor {
                handle,
                color,
                emissive,
            } => {
                if let Some(&entity) = handles.get(&handle) {
                    if let Some(sprite) = world.get_component_mut::<Sprite2D>(entity) {
                        sprite.color = Color::rgba(color[0], color[1], color[2], color[3]);
                        if let Some(em) = emissive {
                            sprite.emissive = em;
                        }
                    }
                }
            }
            ScriptCmd::SetCamera { x, y, half_height } => {
                let cam = world.resource_or_default::<Camera2D>();
                cam.position = Vec2::new(x, y);
                if let Some(hh) = half_height {
                    cam.half_height = hh.max(0.5);
                }
            }
            ScriptCmd::SetPostProcess {
                bloom_intensity,
                saturation,
                exposure,
            } => {
                let _ = apply_scene_command(
                    world,
                    SceneCommand::SetPostProcess(PostProcessPatch {
                        bloom_intensity,
                        saturation,
                        exposure,
                        ..Default::default()
                    }),
                );
            }
            ScriptCmd::SetHud { bars, status_title } => {
                let hud = world.resource_or_default::<HudOverlay>();
                hud.bars = bars
                    .into_iter()
                    .map(|b| HudBar {
                        x: b.x,
                        y: b.y,
                        width: b.width,
                        height: b.height,
                        fill: b.fill,
                        color: Color::rgba(b.color[0], b.color[1], b.color[2], b.color[3]),
                        bg_color: Color::rgba(
                            b.bg_color[0],
                            b.bg_color[1],
                            b.bg_color[2],
                            b.bg_color[3],
                        ),
                    })
                    .collect();
                if let Some(title) = status_title {
                    hud.status_title = title;
                }
            }
            ScriptCmd::PlaySound { sound } => {
                if let Some(sfx) = SoundEffect::from_name(&sound) {
                    world.send_event(PlaySoundEvent(sfx));
                }
            }
            ScriptCmd::Log { message } => {
                tracing::info!(target: "phi_script", "{message}");
            }
        }
    }
}
