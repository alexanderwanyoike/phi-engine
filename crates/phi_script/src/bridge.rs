use std::borrow::Cow;
use std::collections::HashMap;

use phi_audio::{PlaySoundEvent, SoundEffect};
use phi_core::{
    Color, Entity, Name, PauseReason, Quat, Tag, Time, Transform2D, Transform3D, Vec2, Vec3, World,
};
use phi_input::InputSnapshot;
use phi_scene::{
    apply_scene_command, descendants, despawn_tree, Body, Camera2D, Camera3D, CharacterBody,
    Collider2D, Collider3D, Material3D, Mesh3D, MeshShape3D, PhysicsFields, PointLight,
    PostProcessPatch, SceneCommand, SceneError, SceneLibrary, ScriptComponents, Shape2D, SpotLight,
    Sprite2D,
};
use phi_ui::{ElementId, UiEvent, UiTree, UiViewport};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::command_error::CommandError;
use crate::quit_control::QuitControl;
use crate::scene_change::SceneChange;
use crate::script_phase::ScriptPhase;
use crate::script_rotation::{script_rotation, RotationError};
use crate::script_ui::ScriptUi;
use crate::ui_command_error::UiCommandError;
use crate::wire_body_pose::WireBodyPose3D;
use crate::wire_physics_event::WirePhysicsEvent;
use crate::wire_ui_create::WireUiCreate;
use crate::wire_viewport::WireViewport;

#[derive(Debug, Serialize, Deserialize)]
pub struct WireTransform2D {
    pub x: f32,
    pub y: f32,
    pub rotation: f32,
    pub scale_x: f32,
    pub scale_y: f32,
    pub z: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WireSprite2D {
    pub color: [f32; 4],
    pub emissive: f32,
    pub shape: Shape2D,
    pub visible: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WireTransform3D {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// `[x, y, z, w]` of a quaternion.
    pub rotation: [f32; 4],
    pub scale_x: f32,
    pub scale_y: f32,
    pub scale_z: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WireMesh3D {
    pub shape: MeshShape3D,
    pub albedo: [f32; 4],
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: [f32; 4],
    pub emissive_strength: f32,
    pub visible: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WirePointLight {
    pub color: [f32; 4],
    pub intensity: f32,
    pub radius: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WireSpotLight {
    pub color: [f32; 4],
    pub intensity: f32,
    pub range: f32,
    pub inner_angle: f32,
    pub outer_angle: f32,
    pub shadows: bool,
}

impl From<&SpotLight> for WireSpotLight {
    fn from(light: &SpotLight) -> Self {
        let light = light.normalized();
        Self {
            color: light.color.to_array(),
            intensity: light.intensity,
            range: light.range,
            inner_angle: light.inner_angle,
            outer_angle: light.outer_angle,
            shadows: light.shadows,
        }
    }
}

impl From<WireSpotLight> for SpotLight {
    fn from(light: WireSpotLight) -> Self {
        Self {
            color: Color::rgba(
                light.color[0],
                light.color[1],
                light.color[2],
                light.color[3],
            ),
            intensity: light.intensity,
            range: light.range,
            inner_angle: light.inner_angle,
            outer_angle: light.outer_angle,
            shadows: light.shadows,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct WireScriptAttachment<'a> {
    pub component: &'a str,
    pub props: &'a serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct WireEntity<'a> {
    pub id: i64,
    pub name: Option<&'a str>,
    pub tag: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform2d: Option<WireTransform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sprite2d: Option<WireSprite2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<WireTransform3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mesh3d: Option<WireMesh3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point_light: Option<WirePointLight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spot_light: Option<WireSpotLight>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<&'a Body>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collider2d: Option<&'a Collider2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collider3d: Option<&'a Collider3D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub character_body: Option<&'a CharacterBody>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<WireScriptAttachment<'a>>,
}

#[derive(Debug, Serialize)]
pub struct StepPayload<'a> {
    pub phase: ScriptPhase,
    pub dt: f32,
    pub fixed_dt: f32,
    pub elapsed: f64,
    pub frame: u64,
    pub paused: bool,
    pub pause_reason: Option<PauseReason>,
    pub input: InputSnapshot,
    pub viewport: WireViewport,
    /// The element events of this frame. Only the update phase gets them, so that each
    /// event reaches the scripts once, also while the game is paused.
    pub ui_events: Vec<UiEvent>,
    /// The host can close the game, so `Game.quit()` works.
    pub can_quit: bool,
    pub collision_layers: Cow<'a, [String]>,
    /// The current data of the entities that the scripts have not accepted, in ID order.
    pub new_entities: Vec<WireEntity<'a>>,
    pub body_poses: Vec<WireBodyPose3D>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub physics_events: Vec<WirePhysicsEvent>,
    pub rejected_spawns: &'a [i64],
    /// All the entities in the world, so that the scripts can find the removed ones.
    pub live_ids: Vec<i64>,
    /// The last step failed, so the world may not have its changes.
    pub last_step_failed: bool,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum RuntimeCommand {
    Spawn {
        local_id: i64,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        tag: Option<String>,
        #[serde(default)]
        transform2d: Option<WireTransform2D>,
        #[serde(default)]
        sprite2d: Option<WireSprite2D>,
        #[serde(default)]
        transform3d: Option<WireTransform3D>,
        #[serde(default)]
        mesh3d: Option<WireMesh3D>,
        #[serde(default)]
        point_light: Option<WirePointLight>,
        #[serde(default)]
        spot_light: Option<WireSpotLight>,
        #[serde(flatten)]
        physics: PhysicsFields,
    },
    SyncEntity {
        id: i64,
        #[serde(default)]
        transform2d: Option<WireTransform2D>,
        #[serde(default)]
        sprite2d: Option<WireSprite2D>,
        #[serde(default)]
        transform3d: Option<WireTransform3D>,
        #[serde(default)]
        mesh3d: Option<WireMesh3D>,
        #[serde(default)]
        point_light: Option<WirePointLight>,
        #[serde(default)]
        spot_light: Option<WireSpotLight>,
        #[serde(flatten)]
        physics: PhysicsFields,
    },
    ApplyImpulse {
        id: i64,
        impulse: [f32; 3],
    },
    Despawn {
        id: i64,
    },
    #[serde(rename = "set_camera_2d")]
    SetCamera2d {
        x: f32,
        y: f32,
        #[serde(default)]
        half_height: Option<f32>,
    },
    #[serde(rename = "set_camera_3d")]
    SetCamera3d {
        position: [f32; 3],
        target: [f32; 3],
        #[serde(default)]
        fov_y_degrees: Option<f32>,
    },
    SetPostProcess {
        #[serde(default)]
        bloom_intensity: Option<f32>,
        #[serde(default)]
        saturation: Option<f32>,
        #[serde(default)]
        exposure: Option<f32>,
    },
    PlaySound {
        sound: String,
    },
    SetPaused {
        paused: bool,
    },
    SetTextScale {
        scale: f32,
    },
    Quit,
    ChangeScene {
        path: String,
    },
    UiCreate(WireUiCreate),
    UiUpdate {
        id: ElementId,
        props: Map<String, Value>,
    },
    UiRemove {
        id: ElementId,
    },
    Log {
        message: String,
    },
}

/// Gives an ID to each new entity. Returns the full data of those after `last_accepted_id`.
/// Entities that scripts add have IDs below zero, so this does not include them.
pub fn serialize_world_entities<'a>(
    world: &'a World,
    world_to_js: &mut HashMap<Entity, i64>,
    js_to_world: &mut HashMap<i64, Entity>,
    next_world_js_id: &mut i64,
    last_accepted_id: i64,
) -> Vec<WireEntity<'a>> {
    let mut out = Vec::new();
    for entity in world.entities() {
        let js_id = *world_to_js.entry(entity).or_insert_with(|| {
            let assigned = *next_world_js_id;
            *next_world_js_id += 1;
            js_to_world.insert(assigned, entity);
            assigned
        });
        if js_id <= last_accepted_id {
            continue;
        }

        let transform2d = world
            .get_component::<Transform2D>(entity)
            .map(|t| WireTransform2D {
                x: t.position.x,
                y: t.position.y,
                rotation: t.rotation,
                scale_x: t.scale.x,
                scale_y: t.scale.y,
                z: t.z,
            });
        let sprite2d = world
            .get_component::<Sprite2D>(entity)
            .map(|s| WireSprite2D {
                color: s.color.to_array(),
                emissive: s.emissive,
                shape: s.shape,
                visible: s.visible,
            });
        let transform3d = world
            .get_component::<Transform3D>(entity)
            .map(|t| WireTransform3D {
                x: t.position.x,
                y: t.position.y,
                z: t.position.z,
                rotation: t.rotation.to_array(),
                scale_x: t.scale.x,
                scale_y: t.scale.y,
                scale_z: t.scale.z,
            });
        let mesh3d = world.get_component::<Mesh3D>(entity).map(|m| WireMesh3D {
            shape: m.shape,
            albedo: m.material.albedo.to_array(),
            metallic: m.material.metallic,
            roughness: m.material.roughness,
            emissive: m.material.emissive.to_array(),
            emissive_strength: m.material.emissive_strength,
            visible: m.visible,
        });
        let point_light = world
            .get_component::<PointLight>(entity)
            .map(|p| WirePointLight {
                color: p.color.to_array(),
                intensity: p.intensity,
                radius: p.radius,
            });
        let scripts = world
            .get_component::<ScriptComponents>(entity)
            .map(|sc| {
                sc.0.iter()
                    .map(|a| WireScriptAttachment {
                        component: a.component.as_str(),
                        props: &a.props,
                    })
                    .collect()
            })
            .unwrap_or_default();

        out.push(WireEntity {
            id: js_id,
            name: world.get_component::<Name>(entity).map(|n| n.0.as_str()),
            tag: world.get_component::<Tag>(entity).map(|t| t.0.as_str()),
            transform2d,
            sprite2d,
            transform3d,
            mesh3d,
            point_light,
            spot_light: world
                .get_component::<SpotLight>(entity)
                .map(WireSpotLight::from),
            body: world.get_component::<Body>(entity),
            collider2d: world.get_component::<Collider2D>(entity),
            collider3d: world.get_component::<Collider3D>(entity),
            character_body: world.get_component::<CharacterBody>(entity),
            scripts,
        });
    }
    // The world uses the slots of removed entities again, so its order is not the ID order.
    out.sort_by_key(|entity| entity.id);
    out
}

pub fn live_script_ids(world: &World, world_to_js: &HashMap<Entity, i64>) -> Vec<i64> {
    world
        .entities()
        .iter()
        .filter_map(|entity| world_to_js.get(entity).copied())
        .collect()
}

/// Applies the commands in order. Gives the errors of the commands that Rust refused. The other
/// commands still apply.
pub fn apply_runtime_commands(
    world: &mut World,
    js_to_world: &mut HashMap<i64, Entity>,
    world_to_js: &mut HashMap<Entity, i64>,
    script_spawned: &mut Vec<Entity>,
    ui: &mut ScriptUi,
    cmds: Vec<RuntimeCommand>,
) -> Vec<CommandError> {
    let mut errors = Vec::new();
    for cmd in cmds {
        match cmd {
            RuntimeCommand::Spawn {
                local_id,
                name,
                tag,
                transform2d,
                sprite2d,
                transform3d,
                mesh3d,
                point_light,
                spot_light,
                physics,
            } => {
                let entity = world.spawn();
                if let Some(n) = name {
                    world.insert_component(entity, Name(n));
                }
                if let Some(t) = tag {
                    world.insert_component(entity, Tag(t));
                }
                apply_entity_components(world, entity, transform2d, sprite2d, mesh3d, point_light);
                if let Some(t) = transform3d {
                    let error = apply_transform3d(world, entity, local_id, t).err();
                    errors.extend(error.map(CommandError::from));
                }
                apply_spot_light(world, entity, spot_light);
                if let Err(error) = apply_physics_fields(world, entity, physics) {
                    errors.push(CommandError::SpawnPhysics {
                        local_id,
                        source: error,
                    });
                    world.despawn(entity);
                    continue;
                }
                js_to_world.insert(local_id, entity);
                world_to_js.insert(entity, local_id);
                script_spawned.push(entity);
            }
            RuntimeCommand::SyncEntity {
                id,
                transform2d,
                sprite2d,
                transform3d,
                mesh3d,
                point_light,
                spot_light,
                physics,
            } => {
                if let Some(&entity) = js_to_world.get(&id) {
                    if world.is_alive(entity) {
                        apply_entity_components(
                            world,
                            entity,
                            transform2d,
                            sprite2d,
                            mesh3d,
                            point_light,
                        );
                        if let Some(t) = transform3d {
                            let error = apply_transform3d(world, entity, id, t).err();
                            errors.extend(error.map(CommandError::from));
                        }
                        apply_spot_light(world, entity, spot_light);
                        errors.extend(
                            apply_physics_fields(world, entity, physics)
                                .err()
                                .map(CommandError::from),
                        );
                    }
                }
            }
            RuntimeCommand::ApplyImpulse { id, impulse } => match js_to_world.get(&id) {
                Some(entity) => errors.extend(
                    apply_scene_command(
                        world,
                        SceneCommand::ApplyImpulse {
                            id: entity.to_u64(),
                            impulse: Vec3::from_array(impulse),
                        },
                    )
                    .err()
                    .map(CommandError::from),
                ),
                None => errors.push(CommandError::UnknownImpulseBody(id)),
            },
            RuntimeCommand::Despawn { id } => {
                if let Some(&entity) = js_to_world.get(&id) {
                    for removed in descendants(world, entity).into_iter().chain([entity]) {
                        if let Some(removed_id) = world_to_js.remove(&removed) {
                            js_to_world.remove(&removed_id);
                        }
                    }
                    despawn_tree(world, entity);
                }
            }
            RuntimeCommand::SetCamera2d { x, y, half_height } => {
                let cam = world.resource_or_default::<Camera2D>();
                cam.position = Vec2::new(x, y);
                if let Some(hh) = half_height {
                    cam.half_height = hh.max(0.5);
                }
            }
            RuntimeCommand::SetCamera3d {
                position,
                target,
                fov_y_degrees,
            } => {
                let cam = world.resource_or_default::<Camera3D>();
                cam.position = Vec3::from_array(position);
                cam.target = Vec3::from_array(target);
                if let Some(fov) = fov_y_degrees {
                    cam.fov_y_degrees = fov.clamp(15.0, 110.0);
                }
            }
            RuntimeCommand::SetPostProcess {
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
            RuntimeCommand::PlaySound { sound } => {
                if let Some(sfx) = SoundEffect::from_name(&sound) {
                    world.send_event(PlaySoundEvent(sfx));
                }
            }
            RuntimeCommand::SetPaused { paused } => {
                world.resource_or_default::<Time>().paused = paused.then_some(PauseReason::Game);
            }
            RuntimeCommand::SetTextScale { scale } => {
                let viewport = world.resource_or_default::<UiViewport>();
                let error = viewport.set_text_scale(scale).err();
                errors.extend(error.map(|error| UiCommandError::from(error).into()));
            }
            RuntimeCommand::Quit => world.resource_or_default::<QuitControl>().request(),
            RuntimeCommand::ChangeScene { path } => {
                match world.resource_or_default::<SceneLibrary>().get(&path) {
                    Ok(scene) => {
                        let scene = SceneChange(scene.clone());
                        world.insert_resource(scene);
                    }
                    Err(error) => errors.push(error.into()),
                }
            }
            RuntimeCommand::UiCreate(create) => {
                let tree = world.resource_or_default::<UiTree>();
                errors.extend(ui.create(tree, create).err().map(CommandError::from));
            }
            RuntimeCommand::UiUpdate { id, props } => {
                let tree = world.resource_or_default::<UiTree>();
                errors.extend(ui.update(tree, id, props).err().map(CommandError::from));
            }
            RuntimeCommand::UiRemove { id } => {
                let tree = world.resource_or_default::<UiTree>();
                errors.extend(ui.remove(tree, id).err().map(CommandError::from));
            }
            RuntimeCommand::Log { message } => {
                tracing::info!(target: "phi_script", "{message}");
            }
        }
    }
    errors
}

fn apply_physics_fields(
    world: &mut World,
    entity: Entity,
    fields: PhysicsFields,
) -> Result<(), SceneError> {
    if fields.is_empty() {
        return Ok(());
    }
    apply_scene_command(
        world,
        SceneCommand::SetPhysics {
            id: entity.to_u64(),
            fields: Box::new(fields),
        },
    )?;
    Ok(())
}

fn apply_spot_light(world: &mut World, entity: Entity, light: Option<WireSpotLight>) {
    if let Some(light) = light {
        world.insert_component(entity, SpotLight::from(light).normalized());
    }
}

fn apply_entity_components(
    world: &mut World,
    entity: Entity,
    transform2d: Option<WireTransform2D>,
    sprite2d: Option<WireSprite2D>,
    mesh3d: Option<WireMesh3D>,
    point_light: Option<WirePointLight>,
) {
    if let Some(t) = transform2d {
        world.insert_component(
            entity,
            Transform2D {
                position: Vec2::new(t.x, t.y),
                rotation: t.rotation,
                scale: Vec2::new(t.scale_x, t.scale_y),
                z: t.z,
            },
        );
    }
    if let Some(s) = sprite2d {
        world.insert_component(
            entity,
            Sprite2D {
                color: Color::rgba(s.color[0], s.color[1], s.color[2], s.color[3]),
                emissive: s.emissive,
                shape: s.shape,
                visible: s.visible,
            },
        );
    }
    if let Some(m) = mesh3d {
        world.insert_component(
            entity,
            Mesh3D {
                shape: m.shape,
                material: Material3D {
                    albedo: Color::rgba(m.albedo[0], m.albedo[1], m.albedo[2], m.albedo[3]),
                    metallic: m.metallic,
                    roughness: m.roughness,
                    emissive: Color::rgba(
                        m.emissive[0],
                        m.emissive[1],
                        m.emissive[2],
                        m.emissive[3],
                    ),
                    emissive_strength: m.emissive_strength,
                },
                visible: m.visible,
            },
        );
    }
    if let Some(p) = point_light {
        world.insert_component(
            entity,
            PointLight {
                color: Color::rgba(p.color[0], p.color[1], p.color[2], p.color[3]),
                intensity: p.intensity,
                radius: p.radius,
            },
        );
    }
}

/// Applies the position and the scale also when Rust refuses the rotation. The entity then keeps
/// its old rotation.
fn apply_transform3d(
    world: &mut World,
    entity: Entity,
    script_id: i64,
    t: WireTransform3D,
) -> Result<(), RotationError> {
    let old_rotation = world
        .get_component::<Transform3D>(entity)
        .map_or(Quat::IDENTITY, |old| old.rotation);
    // Keep the exact simulated quaternion when another component changed.
    let rotation = if Quat::from_array(t.rotation) == old_rotation {
        Ok(old_rotation)
    } else {
        script_rotation(script_id, t.rotation)
    };
    world.insert_component(
        entity,
        Transform3D {
            position: Vec3::new(t.x, t.y, t.z),
            rotation: rotation.as_ref().copied().unwrap_or(old_rotation),
            scale: Vec3::new(t.scale_x, t.scale_y, t.scale_z),
        },
    );
    rotation.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use phi_scene::{set_parent, KeepTransform};

    #[test]
    fn a_raw_sync_keeps_the_old_rotation_and_applies_position_and_scale() {
        let mut world = World::new();
        let entity = world.spawn();
        let old_rotation = Quat::from_rotation_x(0.5);
        world.insert_component(entity, Transform3D::default().with_rotation(old_rotation));
        let command = serde_json::from_str(
            r#"{"op":"sync_entity","id":1,"transform3d":{
                "x":2,"y":3,"z":4,"rotation":[0,0,0,0],"scale_x":5,"scale_y":6,"scale_z":7
            }}"#,
        )
        .unwrap();

        let errors = apply_runtime_commands(
            &mut world,
            &mut HashMap::from([(1, entity)]),
            &mut HashMap::from([(entity, 1)]),
            &mut Vec::new(),
            &mut ScriptUi::default(),
            vec![command],
        );

        assert!(matches!(&errors[..], [CommandError::Rotation(error)] if error.id == 1));
        let transform = world.get_component::<Transform3D>(entity).unwrap();
        assert_eq!(transform.rotation, old_rotation);
        assert_eq!(transform.position, Vec3::new(2.0, 3.0, 4.0));
        assert_eq!(transform.scale, Vec3::new(5.0, 6.0, 7.0));
    }

    #[test]
    fn a_spawn_with_an_unknown_collider_layer_does_not_make_an_entity() {
        let mut world = World::new();
        let mut js_to_world = HashMap::new();
        let mut world_to_js = HashMap::new();
        let mut spawned = Vec::new();
        let command: RuntimeCommand = serde_json::from_value(serde_json::json!({
            "op": "spawn",
            "local_id": -1,
            "name": "Bad spawn",
            "collider3d": {"layers": ["ghost"]}
        }))
        .unwrap();
        let errors = apply_runtime_commands(
            &mut world,
            &mut js_to_world,
            &mut world_to_js,
            &mut spawned,
            &mut ScriptUi::default(),
            vec![command],
        );
        assert_eq!(errors.len(), 1, "a spawn with an unknown layer must fail");
        let error = errors[0].to_string();
        assert!(error.contains("ghost"), "{error}");
        assert!(error.contains("spawn"), "{error}");
        assert!(error.contains("collider3d.layers[0]"), "{error}");
        assert_eq!(world.entity_count(), 0);
        assert!(js_to_world.is_empty() && world_to_js.is_empty() && spawned.is_empty());
    }

    #[test]
    fn a_despawn_forgets_the_script_ids_of_the_removed_tree() {
        let mut world = World::new();
        let [root, child, grandchild] = [world.spawn(), world.spawn(), world.spawn()];
        set_parent(&mut world, child, Some(root), KeepTransform::Local).unwrap();
        set_parent(&mut world, grandchild, Some(child), KeepTransform::Local).unwrap();
        let mut js_to_world = HashMap::from([(1, root), (2, child), (3, grandchild)]);
        let mut world_to_js = HashMap::from([(root, 1), (child, 2), (grandchild, 3)]);

        let errors = apply_runtime_commands(
            &mut world,
            &mut js_to_world,
            &mut world_to_js,
            &mut Vec::new(),
            &mut ScriptUi::default(),
            vec![RuntimeCommand::Despawn { id: 1 }],
        );

        assert!(errors.is_empty());
        assert!(js_to_world.is_empty());
        assert!(world_to_js.is_empty());
    }

    #[test]
    fn each_entity_is_sent_in_full_until_the_scripts_accept_it() {
        let mut world = World::new();
        let mut world_to_js = HashMap::new();
        let mut js_to_world = HashMap::new();
        let mut next_id = 1;
        let mut send = |world: &World, last_accepted_id: i64| -> Vec<i64> {
            serialize_world_entities(
                world,
                &mut world_to_js,
                &mut js_to_world,
                &mut next_id,
                last_accepted_id,
            )
            .iter()
            .map(|entity| entity.id)
            .collect()
        };

        let first = world.spawn();
        world.spawn();
        assert_eq!(send(&world, 0), [1, 2]);
        assert_eq!(send(&world, 0), [1, 2]);
        assert!(send(&world, 2).is_empty());

        // Entity 4 uses the first slot again, but the scripts must receive entity 3 first.
        world.spawn();
        assert_eq!(send(&world, 2), [3]);
        world.despawn(first);
        world.spawn();
        assert_eq!(send(&world, 2), [3, 4]);
    }
}
