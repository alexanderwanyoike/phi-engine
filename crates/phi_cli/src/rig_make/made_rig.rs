use std::collections::BTreeSet;

use phi_engine::core::Vec3;
use phi_engine::scene::{
    nearest_name, JointFile, JointKindName, ModelNode, PhysicsRigFile, RigPartFile,
};

use super::error::{hint, RigMakeError};
use super::joint_angles::JointAngles;
use super::model_source::ModelSource;
use super::part_shape::part_shape;
use super::skin_radii::SkinRadii;
use super::RigMakeArgs;

/// The limits of a ball for a model with no clips.
const DEFAULT_SWING_DEGREES: f32 = 45.0;
const DEFAULT_TWIST_DEGREES: [f32; 2] = [-30.0, 30.0];

/// A rig for the bones of a model, and the angles of the clips for each part with a joint.
pub(super) struct MadeRig {
    pub file: PhysicsRigFile,
    angles: Vec<(String, JointAngles)>,
    no_clips: bool,
}

impl MadeRig {
    /// The rig of the bones of `args`. `placement_scale` is the scale of the model node.
    pub fn new(
        args: &RigMakeArgs,
        source: &ModelSource,
        model_file: &str,
        placement_scale: Vec3,
    ) -> Result<Self, RigMakeError> {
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
        let skin_radii = SkinRadii::new(nodes, &bones, &source.skinned);
        let mut all_angles = Vec::new();
        let mut parts = Vec::with_capacity(bones.len());
        for &bone in &bones {
            let shape = part_shape(nodes, bone, skin_radii.of(bone), placement_scale)?;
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
        Ok(Self {
            file: PhysicsRigFile::new(args.layers.clone(), args.mask.clone(), parts),
            angles: all_angles,
            no_clips: source.clips.is_empty(),
        })
    }

    /// The angles of each joint, so that a person can change a ball into a hinge.
    pub fn angle_text(&self) -> String {
        let has_joint = self.file.parts.iter().any(|part| part.joint.is_some());
        if self.no_clips && has_joint {
            let [low, high] = DEFAULT_TWIST_DEGREES;
            return format!(
                "The model has no clips, so each ball has swing_degrees {DEFAULT_SWING_DEGREES} \
                 and twist_degrees [{low}, {high}].\n"
            );
        }
        if self.angles.is_empty() {
            return String::new();
        }
        let lines: String = self
            .angles
            .iter()
            .map(|(bone, angles)| format!("  {bone}: {}\n", angles.axes_text()))
            .collect();
        format!(
            "The angles of each part from its rest pose in the clips, in degrees around x, y and \
             z of its bone:\n{lines}To make a hinge of a part that turns around one axis, change \
             its joint by hand.\n"
        )
    }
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
