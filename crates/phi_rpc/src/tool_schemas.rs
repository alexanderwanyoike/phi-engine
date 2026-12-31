use serde_json::{json, Value};

use crate::animation_tool_schemas::animation_tool_definitions;
use crate::audio_tool_schemas::audio_tool_definitions;
use crate::cloth_tool_schemas::cloth_tool_definitions;
use crate::display_tool_schemas::display_tool_definitions;
use crate::particle_tool_schemas::particle_tool_definitions;
use crate::physics_tool_schemas::physics_tool_definitions;
use crate::ragdoll_tool_schemas::ragdoll_tool_definitions;
use crate::save_tool_schemas::save_tool_definitions;
use crate::settings_tool_schemas::settings_tool_definitions;
use crate::tree_tool_schemas::tree_tool_definitions;
use crate::vibration_tool_schemas::vibration_tool_definitions;

pub(crate) fn raw_tool_definitions() -> Value {
    let mut tools = json!([
        {
            "name": "engine_get_state",
            "rpcMethod": "engine.state",
            "description": "Inspect live engine frame count, elapsed time, entity count, active plugins, cameras, and HDR bloom/color-grading settings.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "scene_list_entities",
            "rpcMethod": "scene.list",
            "description": "List all 2D and 3D entities in the live scene. Each entity has its parent and children IDs, hidden, the prefab file of an instance root, its local transform and its world transform of this moment.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "scene_get_tree",
            "rpcMethod": "scene.tree",
            "description": "List the root IDs and the entities of scene_list_entities, with parent and child IDs in child order.",
            "inputSchema": { "type": "object", "required": [], "properties": {} }
        },
        {
            "name": "scene_spawn_entity",
            "rpcMethod": "scene.spawn",
            "description": "Spawn a new glowing 2D SDF/sprite entity in the live scene.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "tag": { "type": "string" },
                    "parent": { "type": "integer", "description": "The ID of the parent. The transform is then local to it. Without it, the entity is a root." },
                    "x": { "type": "number" },
                    "y": { "type": "number" },
                    "z": { "type": "number" },
                    "rotation": { "type": "number" },
                    "scale_x": { "type": "number" },
                    "scale_y": { "type": "number" },
                    "color": { "type": "array", "items": { "type": "number" }, "minItems": 4, "maxItems": 4 },
                    "emissive": { "type": "number" },
                    "shape": { "type": "string", "enum": ["quad", "circle", "ring", "diamond", "triangle"] },
                    "shape_half_size": { "type": "number", "exclusiveMinimum": 0, "description": "The half size of the shape at a scale of 1. The default is 1." }
                }
            }
        },
        {
            "name": "scene_spawn_mesh3d",
            "rpcMethod": "scene.spawn3d",
            "description": "Spawn a 3D PBR mesh (cube, sphere, plane, cylinder, pyramid) with optional emissive bloom and point light.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string" },
                    "tag": { "type": "string" },
                    "parent": { "type": "integer", "description": "The ID of the parent. The transform is then local to it. Without it, the entity is a root." },
                    "position": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 },
                    "scale": { "type": "array", "items": { "type": "number" }, "minItems": 3, "maxItems": 3 },
                    "shape": { "type": "string", "enum": ["cube", "sphere", "plane", "cylinder", "pyramid"] },
                    "albedo": { "type": "array", "items": { "type": "number" }, "minItems": 4, "maxItems": 4 },
                    "metallic": { "type": "number" },
                    "roughness": { "type": "number" },
                    "emissive_strength": { "type": "number" },
                    "point_light_radius": { "type": "number" }
                }
            }
        },
        {
            "name": "scene_spawn_spot_light",
            "rpcMethod": "scene.spawn_spot_light",
            "description": "Create a spot light that points along its local negative Z axis.",
            "inputSchema": {
                "type": "object",
                "required": ["light"],
                "properties": {
                    "name": { "type": "string" },
                    "tag": { "type": "string" },
                    "position": vec3_schema("Position in world units."),
                    "rotation": vec3_schema("XYZ Euler angles in radians."),
                    "light": spot_light_schema()
                },
                "additionalProperties": false
            }
        },
        {
            "name": "scene_set_spot_light",
            "rpcMethod": "scene.set_spot_light",
            "description": "Set the spot light on an existing entity and optionally change its position or rotation.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "light"],
                "properties": {
                    "id": { "type": "integer" },
                    "position": vec3_schema("Position in world units."),
                    "rotation": vec3_schema("XYZ Euler angles in radians."),
                    "light": spot_light_schema()
                },
                "additionalProperties": false
            }
        },
        {
            "name": "scene_set_shadow_markers",
            "rpcMethod": "scene.set_shadow_markers",
            "description": "Add or remove a mesh shadow marker. True adds the marker and false removes it. A missing marker keeps its state.",
            "inputSchema": {
                "type": "object",
                "required": ["id", "patch"],
                "properties": {
                    "id": { "type": "integer" },
                    "patch": {
                        "type": "object",
                        "properties": {
                            "not_shadow_caster": { "type": "boolean" },
                            "not_shadow_receiver": { "type": "boolean" }
                        },
                        "additionalProperties": false
                    }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "scene_update_entity",
            "rpcMethod": "scene.update",
            "description": "Modify an existing 2D or 3D entity's transform, color, shape, visibility, hidden tree, HDR emissive glow, or the material of its 3D mesh.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": {
                    "id": { "type": "integer" },
                    "x": { "type": "number" },
                    "y": { "type": "number" },
                    "z": { "type": "number" },
                    "rotation": { "type": "number" },
                    "rotation3d": { "type": "array", "items": { "type": "number" }, "minItems": 4, "maxItems": 4 },
                    "scale_x": { "type": "number" },
                    "scale_y": { "type": "number" },
                    "color": { "type": "array", "items": { "type": "number" }, "minItems": 4, "maxItems": 4 },
                    "emissive": { "type": "number" },
                    "shape": { "type": "string", "enum": ["quad", "circle", "ring", "diamond", "triangle"] },
                    "shape_half_size": { "type": "number", "exclusiveMinimum": 0, "description": "The half size of the shape at a scale of 1." },
                    "visible": { "type": "boolean" },
                    "hidden": { "type": "boolean", "description": "true takes the entity and all entities below it out of the picture. Physics, scripts, animation and sound go on." },
                    "material": material_patch_schema()
                }
            }
        },
        {
            "name": "scene_despawn_entity",
            "rpcMethod": "scene.despawn",
            "description": "Remove an entity and all its descendants from the live scene by ID.",
            "inputSchema": {
                "type": "object",
                "required": ["id"],
                "properties": { "id": { "type": "integer" } }
            }
        },
        {
            "name": "assets_inspect_file",
            "rpcMethod": "assets.inspect",
            "description": "Inspect the skins, bones, meshes, clips and preparation warnings of a local glTF model file in assets/.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": model_file_schema()
                }
            }
        },
        {
            "name": "scene_export_json",
            "rpcMethod": "scene.export",
            "description": "Export the active scene as a scene file of the current version. It keeps cameras, lighting, post-process settings, physics data and particles. Each root has its children nested in order, including bone attachments. If the loader would refuse a physics field, it gives the error of the loader with the id and the name of the entity in place of a file.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "prefab_export_json",
            "rpcMethod": "prefab.export",
            "description": "Export a prefab file with the live animation markers and the changed physics rigs of the model members of one of its instances. The other fields stay as they are in the file.",
            "inputSchema": {
                "type": "object",
                "required": ["path", "id"],
                "properties": {
                    "path": { "type": "string", "description": "The project-relative .pfb file path, such as prefabs/harrow.pfb." },
                    "id": { "type": "integer", "description": "The root entity of an instance of the prefab." }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "scene_load_file",
            "rpcMethod": "scene.load",
            "description": "Load a scene file of the project into the live world. Use a relative .scn path without .., such as scenes/main.scn.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": { "type": "string", "description": "The project-relative .scn file path." }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_set_post_process",
            "rpcMethod": "render.post_process",
            "description": "Live-tune HDR bloom, exposure, saturation, vibrance, contrast, tone mapping and vignette.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "tonemap": { "type": "string", "enum": ["aces", "pbr_neutral", "tony_mc_mapface"] },
                    "bloom_enabled": { "type": "boolean" },
                    "bloom_threshold": { "type": "number" },
                    "bloom_intensity": { "type": "number" },
                    "bloom_knee": { "type": "number" },
                    "exposure": { "type": "number" },
                    "saturation": { "type": "number" },
                    "vibrance": { "type": "number" },
                    "contrast": { "type": "number" },
                    "vignette": { "type": "number", "minimum": 0, "description": "Strength of edge darkening. Zero disables it." }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_set_environment",
            "rpcMethod": "render.environment",
            "description": "Change the sky, the ambient light and the fog of the 3D scene while the game runs. A colour is linear RGBA, for example {\"r\": 0.1, \"g\": 0.1, \"b\": 0.2, \"a\": 1.0}. A missing value keeps its setting. The result gives all the environment.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "sky_zenith": color_schema("The sky colour straight up."),
                    "sky_horizon": color_schema("The sky colour at the horizon."),
                    "sky_horizon_glow": color_schema("A band of light that the sky adds at the horizon. Black adds no band."),
                    "sky_light_intensity": { "type": "number", "minimum": 0, "description": "Intensity of procedural sky light. Zero keeps the legacy ambient light." },
                    "sky_light_rotation": { "type": "number", "description": "Tilt of the sky light about world X, in radians." },
                    "sky_turn": { "type": "number", "description": "Turn of the sky and its light about world Y, in radians. A positive turn is counter-clockwise seen from above. A change of the turn draws the sky light of a sky material again, so a turn in each frame costs that redraw in each frame." },
                    "sky_ambient": color_schema("The ambient light from above."),
                    "ground_ambient": color_schema("The ambient light from below."),
                    "fog_color": color_schema("The colour of the fog. The alpha is the part of the colour that the fog gives to a surface at a very large distance."),
                    "fog_density": { "type": "number", "minimum": 0, "description": "How fast the fog increases with the distance from the camera, for each world unit. 0 gives no fog." },
                    "sky": sky_schema(),
                    "sky_light_file": sky_light_file_schema()
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_graphics",
            "rpcMethod": "render.graphics",
            "description": "Read the requested graphics settings and the effective MSAA and FXAA settings of the game.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "render_set_graphics",
            "rpcMethod": "render.set_graphics",
            "description": "Change graphics settings while the game runs. A missing value keeps its setting. MSAA, FXAA, shadow quality and atlas size take effect on Full and Standard.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "msaa": { "type": "integer", "enum": [1, 4] },
                    "fxaa": { "type": "boolean" },
                    "shadow_quality": { "type": "string", "enum": ["off", "low", "high"] },
                    "shadow_atlas_size": { "type": "integer", "enum": [0, 256, 512, 1024, 2048, 4096], "description": "Size in pixels. Zero selects the level default." },
                    "max_shadowed_point_lights": { "type": "integer", "minimum": 0, "maximum": 8, "description": "Zero selects the level default." },
                    "max_shadowed_spot_lights": { "type": "integer", "minimum": 0, "maximum": 8, "description": "Zero selects the level default." },
                    "ambient_occlusion": { "type": "string", "enum": ["off", "low", "medium", "high", "ultra"] }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_level",
            "rpcMethod": "render.level",
            "description": "Get the current rendering level and adapter. Give a level to request a new maximum level.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "level": { "type": "string", "enum": ["auto", "full", "standard", "basic"] }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "render_stats",
            "rpcMethod": "render.stats",
            "description": "Get the current fps, CPU frame time, rendering level, GPU adapter and pipeline count.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "ui_list_fonts",
            "rpcMethod": "ui.fonts",
            "description": "List the font faces that interface text can use: the engine faces (path null) and each face of [ui] fonts in phi.toml, with its path, family, weight, style, stretch (width class 1 to 9) and cap height as a part of the em size. A Text selects a project face by its path.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "render_textures",
            "rpcMethod": "render.textures",
            "description": "List the render textures, their pixel sizes and all cameras in draw order. Each camera gives its active flag and draw or skip state. An empty camera list means no camera targets the texture.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "render_capture_viewport",
            "rpcMethod": "render.capture",
            "description": "Render the live scene or a named render texture to a PNG file in the project's .phi/captures folder.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "file_name": { "type": "string", "pattern": "^[A-Za-z0-9_-]+\\.png$", "description": "Defaults to viewport.png for the main view or <texture name>.png for a render texture. Give a file name if the texture name is viewport (in any letter case) or contains other characters." },
                    "render_texture": { "type": "string", "description": "Name from render_textures. Without this field, capture the main view." }
                },
                "additionalProperties": false
            }
        },
        {
            "name": "playtest_inject_input",
            "rpcMethod": "playtest.input",
            "description": "Set synthetic input for the actions and axes of phi.toml and the UI actions (ui_up, ui_down, ui_left, ui_right, ui_accept, ui_back, pause). Add mouse movement once to the next frame. The game reads it as device input. To press the focused menu button, set ui_accept to true, step one frame, set it to false, step one frame, and then clear, so that the devices control the action again. The result gives the input of the last frame.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "clear": { "type": "boolean", "description": "First remove synthetic actions and axes. Mouse movement that waits for the next frame stays." },
                    "actions": { "type": "object", "additionalProperties": { "type": "boolean" }, "description": "Action name to pressed (true) or released (false)." },
                    "axes": { "type": "object", "additionalProperties": { "type": "number" }, "description": "Axis name to a value. Phi clamps the value to -1 to 1." },
                    "mouse_delta": { "type": "array", "items": { "type": "number" }, "minItems": 2, "maxItems": 2, "description": "Mouse movement in pixels, with positive x right and positive y down. Added once to the next frame." }
                }
            }
        },
        {
            "name": "playtest_step_frames",
            "rpcMethod": "playtest.step",
            "description": "Advance the game simulation deterministically by N frames. Each frame first waits for the loads that Assets.preload holds.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "count": { "type": "integer", "minimum": 1, "maximum": 3600 },
                    "dt": { "type": "number" }
                }
            }
        }
    ]);
    let tools_list = tools
        .as_array_mut()
        .expect("the tool definitions are an array");
    let after_tree = tools_list
        .iter()
        .position(|tool| tool["name"] == "scene_get_tree")
        .expect("the scene tree tool is in the list")
        + 1;
    tools_list.splice(
        after_tree..after_tree,
        tree_tool_definitions()
            .into_iter()
            .chain(animation_tool_definitions())
            .chain(particle_tool_definitions())
            .chain(physics_tool_definitions())
            .chain(ragdoll_tool_definitions())
            .chain(cloth_tool_definitions())
            .chain(audio_tool_definitions())
            .chain(save_tool_definitions())
            .chain(settings_tool_definitions())
            .chain(vibration_tool_definitions())
            .chain(display_tool_definitions()),
    );
    tools
}

pub(crate) fn model_file_schema() -> Value {
    json!({ "type": "string", "pattern": "^assets/.+\\.[gG][lL]([bB]|[tT][fF])$" })
}

fn vec3_schema(description: &str) -> Value {
    json!({"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3, "description": description})
}

fn spot_light_schema() -> Value {
    json!({
        "type": "object",
        "required": ["color", "intensity", "range", "inner_angle", "outer_angle"],
        "properties": {
            "color": color_schema("The spot light color."),
            "intensity": {"type": "number"},
            "range": {"type": "number", "description": "Maximum distance in world units."},
            "inner_angle": {"type": "number", "description": "Fully lit cone half-angle in radians."},
            "outer_angle": {"type": "number", "description": "Outer cone half-angle in radians."},
            "shadows": {"type": "boolean", "description": "Cast shadows on Full and Standard; defaults to false."},
            "shadow_depth_bias": {"type": "number", "description": "Offset toward the spot light; defaults to 0.02."},
            "shadow_normal_bias": {"type": "number", "description": "Offset in texel diagonals along the normal; defaults to 1.8."},
            "shadow_caster_layers": {
                "description": "The view layers whose meshes cast shadows from this light. \"all\" is the default. An empty list casts no shadow.",
                "oneOf": [
                    {"const": "all"},
                    {"type": "array", "items": {"type": "string"}}
                ]
            }
        },
        "additionalProperties": false
    })
}

fn sky_schema() -> Value {
    json!({
        "description": "\"gradient\" draws the sky colours. A sky material file with \"kind\": \"sky\" and its params draws the sky of the game. The call waits until the file loads.",
        "oneOf": [
            { "const": "gradient" },
            {
                "type": "object",
                "properties": {
                    "material": { "type": "string", "description": "The path of the .mat file, for example assets/materials/space-sky.mat." },
                    "params": { "type": "object", "description": "Values for the params of the material. A missing param keeps the value of the file." }
                },
                "required": ["material"],
                "additionalProperties": false
            }
        ]
    })
}

fn sky_light_file_schema() -> Value {
    let cube = |what: &str| json!({ "type": "string", "description": format!("The path of the {what} cube, a .ktx2 file of the glTF IBL Sampler with R16G16B16A16_SFLOAT texels.") });
    json!({
        "description": "The prefiltered cubes of the sky light, in place of the cubes of the sky. The call waits until both files load. null removes the file.",
        "type": ["object", "null"],
        "properties": {
            "diffuse": cube("Lambertian (diffuse)"),
            "specular": cube("GGX (specular)")
        },
        "required": ["diffuse", "specular"],
        "additionalProperties": false
    })
}

fn material_patch_schema() -> Value {
    let link = json!({
        "description": "An image path, such as assets/images/bumps.png, or { \"render_texture\": \"<name>\" }. null removes the link. The call waits until a new image loads.",
        "oneOf": [
            { "type": "null" },
            { "type": "string" },
            {
                "type": "object",
                "required": ["render_texture"],
                "properties": { "render_texture": { "type": "string" } },
                "additionalProperties": false
            }
        ]
    });
    json!({
        "type": "object",
        "description": "Changes the material of the 3D mesh of the entity. A missing value keeps its setting.",
        "properties": {
            "unlit": { "type": "boolean", "description": "True shows the base colour plus the emissive colour, with no light or shadow." },
            "normal_scale": { "type": "number", "description": "Multiplies x and y of each normal map normal. A finite number, such as 1." },
            "occlusion_strength": { "type": "number", "description": "How much the occlusion map darkens, from 0 to 1." },
            "texture_mapping": { "type": "string", "enum": ["mesh", "screen"], "description": "screen samples the maps at the screen position of each pixel, as a portal disk does." },
            "base_color_texture": link,
            "emissive_texture": link,
            "metallic_roughness_texture": link,
            "occlusion_texture": link,
            "normal_texture": link
        },
        "additionalProperties": false
    })
}

/// The JSON schema of a linear RGBA `Color`.
fn color_schema(description: &str) -> Value {
    json!({
        "type": "object",
        "description": description,
        "required": ["r", "g", "b", "a"],
        "properties": {
            "r": { "type": "number" },
            "g": { "type": "number" },
            "b": { "type": "number" },
            "a": { "type": "number" }
        },
        "additionalProperties": false
    })
}
