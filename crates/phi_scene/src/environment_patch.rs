use phi_core::Color;
use serde::{Deserialize, Serialize};

use crate::{Environment, SkyFile, SkyLightFile};

/// A change of some values of the `Environment`. A missing value keeps its setting.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnvironmentPatch {
    pub sky_zenith: Option<Color>,
    pub sky_horizon: Option<Color>,
    pub sky_horizon_glow: Option<Color>,
    pub sky_ambient: Option<Color>,
    pub ground_ambient: Option<Color>,
    pub sky_light_intensity: Option<f32>,
    pub sky_light_rotation: Option<f32>,
    #[serde(
        default,
        deserialize_with = "crate::environment::deserialize_optional_turn"
    )]
    pub sky_turn: Option<f32>,
    pub fog_color: Option<Color>,
    /// A negative density gives no fog.
    pub fog_density: Option<f32>,
    /// `"gradient"` or `{ material, params }`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sky: Option<SkyFile>,
    /// The diffuse and specular cubes of the sky light. `Some(None)` removes the file.
    #[serde(
        default,
        deserialize_with = "crate::present::present",
        skip_serializing_if = "Option::is_none"
    )]
    pub sky_light_file: Option<Option<SkyLightFile>>,
}

impl EnvironmentPatch {
    pub fn apply(&self, environment: &mut Environment) {
        let colours = [
            (self.sky_zenith, &mut environment.sky_zenith),
            (self.sky_horizon, &mut environment.sky_horizon),
            (self.sky_horizon_glow, &mut environment.sky_horizon_glow),
            (self.sky_ambient, &mut environment.sky_ambient),
            (self.ground_ambient, &mut environment.ground_ambient),
            (self.fog_color, &mut environment.fog_color),
        ];
        for (value, setting) in colours {
            if let Some(value) = value {
                *setting = value;
            }
        }
        if let Some(intensity) = self.sky_light_intensity {
            environment.sky_light_intensity = intensity.max(0.0);
        }
        if let Some(rotation) = self.sky_light_rotation {
            environment.sky_light_rotation = rotation;
        }
        if let Some(turn) = self.sky_turn {
            environment.sky_turn = turn;
        }
        if let Some(density) = self.fog_density {
            environment.fog_density = density.max(0.0);
        }
    }
}
