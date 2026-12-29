//! `phi rig make`: writes the first physics rig of a model into its prefab.

mod args;
mod error;
mod joint_angles;
mod model_node;
mod model_source;
mod part_shape;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use phi_engine::core::Vec3;
use phi_engine::scene::{
    nearest_name, parse_prefab_json, JointFile, JointKindName, ModelNode, PhysicsRigFile,
    RigPartFile, Transform3DOverride,
};
use phi_engine::{ProjectSources, MANIFEST_FILE};
use serde_json::Value;

pub use args::RigMakeArgs;
pub use error::RigMakeError;

use error::hint;
use joint_angles::JointAngles;
use model_node::model_node;
use model_source::ModelSource;
use part_shape::part_shape;

const RIG_FIELD: &str = "physics_rig";
/// The limits of a ball for a model with no clips.
const DEFAULT_SWING_DEGREES: f32 = 45.0;
const DEFAULT_TWIST_DEGREES: [f32; 2] = [-30.0, 30.0];

/// Writes the rig and gives the text for the person.
pub fn run(args: &RigMakeArgs) -> Result<String, RigMakeError> {
    let (project, file) = project_of(&args.prefab)?;
    let sources = ProjectSources::read(&project)?;
    if !sources.manifest.plugins.ragdoll {
        return Err(RigMakeError::RagdollsOff);
    }
    let text = sources
        .prefabs
        .get(&file)
        .ok_or_else(|| RigMakeError::NoPrefab(file.clone()))?;
    check_prefab(&file, text)?;
    let mut prefab: Value = serde_json::from_str(text).expect("the prefab is valid JSON");
    let at = model_node(&prefab, &file, args.node.as_deref())?;
    let node = at.node_mut(&mut prefab);
    if node.get(RIG_FIELD).is_some() {
        return Err(RigMakeError::HasRig {
            node: at.name,
            prefab: file,
        });
    }
    let model_file = node["model"].as_str().unwrap_or_default().to_owned();
    let source = ModelSource::load(&project, &model_file)?;
    let (rig, angles) = rig(args, &source, &model_file, placement_scale(node))?;
    rig.check_fields(
        &format!("prefab {file}: {}", at.path()),
        &sources.manifest.physics.layers,
    )?;
    node[RIG_FIELD] = serde_json::to_value(&rig).expect("a rig is JSON");
    let mut written = serde_json::to_string_pretty(&prefab).expect("a prefab is JSON");
    written.push('\n');
    check_prefab(&file, &written)?;
    let path = project.join(&file);
    fs::write(&path, written).map_err(|source| RigMakeError::Write { path, source })?;
    Ok(format!(
        "{}Wrote physics_rig with {} parts onto {} in {file}.\n",
        angle_text(source.clips.is_empty(), &angles),
        rig.parts.len(),
        at.name
    ))
}

/// The angles of each joint, so that a person can change a ball into a hinge.
fn angle_text(no_clips: bool, angles: &[(String, JointAngles)]) -> String {
    if no_clips {
        let [low, high] = DEFAULT_TWIST_DEGREES;
        return format!(
            "The model has no clips, so each ball has swing_degrees {DEFAULT_SWING_DEGREES} and \
             twist_degrees [{low}, {high}].\n"
        );
    }
    if angles.is_empty() {
        return String::new();
    }
    let lines: String = angles
        .iter()
        .map(|(bone, angles)| format!("  {bone}: {}\n", angles.axes_text()))
        .collect();
    format!(
        "The angles of each part from its rest pose in the clips, in degrees around x, y and z of \
         its bone:\n{lines}To make a hinge of a part that turns around one axis, change its joint \
         by hand.\n"
    )
}

/// The project folder of a prefab file, and the path of the prefab in it.
fn project_of(prefab: &Path) -> Result<(PathBuf, String), RigMakeError> {
    let absolute = prefab.canonicalize().map_err(|source| RigMakeError::Io {
        path: prefab.to_owned(),
        source,
    })?;
    let project = absolute
        .ancestors()
        .skip(1)
        .find(|folder| folder.join(MANIFEST_FILE).is_file())
        .ok_or_else(|| RigMakeError::NoProject(prefab.to_owned()))?;
    let parts: Vec<String> = absolute
        .strip_prefix(project)
        .expect("the project is an ancestor")
        .iter()
        .map(|part| part.to_string_lossy().into_owned())
        .collect();
    Ok((project.to_owned(), parts.join("/")))
}

/// The checks of the loader for the text of a prefab file.
fn check_prefab(file: &str, text: &str) -> Result<(), RigMakeError> {
    parse_prefab_json(text.as_bytes())
        .map(|_| ())
        .map_err(|error| RigMakeError::Prefab {
            prefab: file.to_owned(),
            cause: error.to_string(),
        })
}

fn placement_scale(node: &Value) -> Vec3 {
    node.get("transform3d")
        .and_then(|transform| serde_json::from_value::<Transform3DOverride>(transform.clone()).ok())
        .and_then(|transform| transform.scale)
        .unwrap_or(Vec3::ONE)
}

/// The rig, and the angles of the clips for each part with a joint.
fn rig(
    args: &RigMakeArgs,
    source: &ModelSource,
    model_file: &str,
    placement_scale: Vec3,
) -> Result<(PhysicsRigFile, Vec<(String, JointAngles)>), RigMakeError> {
    let nodes = source.model.nodes();
    let mut seen = BTreeSet::new();
    let bones = args
        .bones
        .iter()
        .map(|name| {
            if !seen.insert(name) {
                return Err(RigMakeError::RepeatedBone(name.clone()));
            }
            bone(nodes, name, model_file)
        })
        .collect::<Result<Vec<usize>, _>>()?;
    let mut all_angles = Vec::new();
    let mut parts = Vec::with_capacity(bones.len());
    for &bone in &bones {
        let shape = part_shape(nodes, bone, placement_scale)?;
        let name = nodes[bone].name.clone();
        let mut joint = None;
        if let Some(above) = part_above(nodes, &bones, bone) {
            let angles = if source.clips.is_empty() {
                None
            } else {
                Some(JointAngles::of_clips(nodes, &source.clips, above, bone)?)
            };
            joint = Some(ball(angles.as_ref()));
            all_angles.extend(angles.map(|angles| (name.clone(), angles)));
        }
        parts.push(RigPartFile {
            bone: name,
            shape: shape.shape,
            offset: shape.offset,
            mass: shape.mass,
            joint,
        });
    }
    let rig = PhysicsRigFile::new(args.layers.clone(), args.mask.clone(), parts);
    Ok((rig, all_angles))
}

/// The first node with the name in depth-first order, as the loader finds a bone.
fn bone(nodes: &[ModelNode], name: &str, model_file: &str) -> Result<usize, RigMakeError> {
    nodes
        .iter()
        .position(|node| node.name == name)
        .ok_or_else(|| {
            let names: Vec<&str> = nodes
                .iter()
                .map(|node| node.name.as_str())
                .filter(|name| !name.is_empty())
                .collect();
            RigMakeError::UnknownBone {
                model: model_file.to_owned(),
                name: name.to_owned(),
                hint: hint(nearest_name(name, &names)),
            }
        })
}

/// The nearest bone above `bone` that has a part.
fn part_above(nodes: &[ModelNode], bones: &[usize], bone: usize) -> Option<usize> {
    let mut above = nodes[bone].parent;
    while let Some(node) = above.filter(|node| !bones.contains(node)) {
        above = nodes[node].parent;
    }
    above
}

/// A ball with the angles of the clips, or the default limits for a model with no clips.
fn ball(angles: Option<&JointAngles>) -> JointFile {
    let (swing, twist) = angles.map_or((DEFAULT_SWING_DEGREES, DEFAULT_TWIST_DEGREES), |angles| {
        (angles.swing_degrees(), angles.twist_degrees())
    });
    JointFile {
        kind: JointKindName::Ball,
        enabled: true,
        anchor: None,
        axis: None,
        limits_degrees: None,
        limits: None,
        swing_degrees: Some(swing),
        twist_degrees: Some(twist.to_vec()),
        rest: None,
    }
}
