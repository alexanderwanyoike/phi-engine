use phi_core::Color;
use serde_json::{Map, Value};

use crate::Environment;

/// The version of the scene files that this version of Phi reads and writes.
pub(crate) const SCENE_VERSION: u32 = 2;

/// The look of each version 1 scene: the sky and the ambient light that a scene with no values
/// got, and the glow and the fog that the shaders added to each scene.
const VERSION_1_ENVIRONMENT: Environment = Environment {
    sky_zenith: Color::rgb(0.03, 0.045, 0.12),
    sky_horizon: Color::rgb(0.11, 0.08, 0.22),
    sky_horizon_glow: Color::rgb(0.108, 0.036, 0.162),
    sky_ambient: Color::rgb(0.16, 0.24, 0.44),
    ground_ambient: Color::rgb(0.09, 0.05, 0.14),
    fog_color: Color::rgba(0.06, 0.05, 0.14, 0.55),
    fog_density: 0.016,
};

/// Changes the JSON of an older scene into the JSON of `SCENE_VERSION`. A scene with no
/// version is a version 1 scene. A value of the wrong type stays, so that the scene type gives
/// the error.
pub(crate) fn upgrade_scene(scene: &mut Value) -> Result<(), String> {
    let Some(scene) = scene.as_object_mut() else {
        return Ok(());
    };
    let Some(version) = scene.get("version").map_or(Some(1), Value::as_u64) else {
        return Ok(());
    };
    if version > u64::from(SCENE_VERSION) {
        return Err(format!(
            "the scene has version {version}, but this version of Phi reads scenes up to version {SCENE_VERSION}"
        ));
    }
    if version < 2 {
        version_1_to_2(scene)?;
    }
    Ok(())
}

/// Version 2 moves the sky colours out of `camera3d` and the ambient light out of
/// `directional_light` into `environment`.
fn version_1_to_2(scene: &mut Map<String, Value>) -> Result<(), String> {
    let mut environment =
        serde_json::to_value(VERSION_1_ENVIRONMENT).map_err(|error| error.to_string())?;
    let Some(values) = environment.as_object_mut() else {
        unreachable!("an Environment is a JSON object");
    };
    for (section, names) in [
        ("camera3d", ["sky_zenith", "sky_horizon"]),
        ("directional_light", ["sky_ambient", "ground_ambient"]),
    ] {
        if let Some(Value::Object(section)) = scene.get_mut(section) {
            for name in names {
                if let Some(value) = section.remove(name) {
                    values.insert(name.to_owned(), value);
                }
            }
        }
    }
    scene.insert("environment".to_owned(), environment);
    scene.insert("version".to_owned(), Value::from(2_u32));
    Ok(())
}
