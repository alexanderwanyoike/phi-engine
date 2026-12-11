use serde::{Deserialize, Serialize};

/// The source data of a model file, including the expectations that it breaks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelReport {
    pub path: String,
    pub version: String,
    pub generator: Option<String>,
    pub scene: Option<ModelSceneReport>,
    pub bones: Vec<ModelBoneReport>,
    pub skins: Vec<ModelSkinReport>,
    pub meshes: Vec<ModelMeshReport>,
    pub clips: Vec<ModelClipReport>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSceneReport {
    pub label: String,
    pub meshes: usize,
    pub skins: usize,
    pub clips: usize,
}

/// A source node, with its parent index in the source file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelBoneReport {
    pub index: usize,
    pub name: String,
    pub parent: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelSkinReport {
    pub label: String,
    pub name: Option<String>,
    pub joint_count: usize,
    pub joint_limit: usize,
    pub root: Option<ModelBoneReport>,
    pub root_scale: Option<[f64; 3]>,
    pub root_world_scale: Option<[f64; 3]>,
    pub joints: Vec<ModelBoneReport>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelMeshReport {
    pub label: String,
    pub name: Option<String>,
    pub vertex_count: usize,
    pub skins: Vec<String>,
    pub weights_per_vertex: usize,
    pub changed_weights: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModelInterpolationReport {
    Step,
    Linear,
    #[serde(rename = "CUBICSPLINE")]
    CubicSpline,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelClipReport {
    pub label: String,
    pub name: String,
    pub length: f32,
    pub keys: usize,
    pub fps: Option<f64>,
    pub interpolation: Vec<ModelInterpolationReport>,
    pub root_motion: Vec<ModelRootMotionReport>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelRootMotionReport {
    pub skin: String,
    pub joint: String,
    pub distance: f64,
}

impl std::fmt::Display for ModelInterpolationReport {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Step => "STEP",
            Self::Linear => "LINEAR",
            Self::CubicSpline => "CUBICSPLINE",
        })
    }
}

impl ModelSkinReport {
    /// Displays the local root scale with one value if all axes have the same scale.
    pub fn root_scale_text(&self) -> Option<String> {
        self.root_scale.map(display_scale)
    }

    /// Displays the world scale when it differs from the local root scale.
    pub fn root_world_scale_text(&self) -> Option<String> {
        self.root_world_scale
            .filter(|&world| {
                self.root_scale
                    .is_some_and(|local| scales_differ(local, world))
            })
            .map(display_scale)
    }
}

pub(crate) fn scales_differ(a: [f64; 3], b: [f64; 3]) -> bool {
    a.into_iter()
        .zip(b)
        .any(|(left, right)| (left - right).abs() > 1e-5)
}

pub(crate) fn display_scale(scale: [f64; 3]) -> String {
    fn concise(value: f64) -> String {
        format!("{value:.6}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
    if (scale[0] - scale[1]).abs() < 1e-5 && (scale[0] - scale[2]).abs() < 1e-5 {
        concise(scale[0])
    } else {
        format!(
            "[{}, {}, {}]",
            concise(scale[0]),
            concise(scale[1]),
            concise(scale[2])
        )
    }
}
