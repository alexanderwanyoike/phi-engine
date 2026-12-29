use phi_engine::animation::{sample_rotation, SamplingError};
use phi_engine::core::{Quat, Vec3};
use phi_engine::scene::{AnimationClip, ModelNode};

/// The room on each side of the angles of the clips.
const MARGIN_DEGREES: f32 = 5.0;

/// The angles of a ball joint in the keys of the clips, from its rest pose, in degrees. The joint
/// turns around +Y of the bone, as the default axis of a ball. Each range contains the rest pose.
#[derive(Debug, Default, PartialEq)]
pub(super) struct JointAngles {
    /// The largest angle between +Y of the bone and +Y of its rest pose.
    pub swing: f32,
    /// The turn around +Y.
    pub twist: [f32; 2],
    /// The turn around x, y and z of the bone, as the parts of the axis times the angle.
    pub axes: [[f32; 2]; 3],
}

impl JointAngles {
    /// The angles of `bone` from the part on `above`, at each rotation key of the bones from
    /// `above` to `bone` in each clip.
    pub fn of_clips(
        nodes: &[ModelNode],
        clips: &[impl AsRef<AnimationClip>],
        above: usize,
        bone: usize,
    ) -> Result<Self, SamplingError> {
        let mut chain = Vec::new();
        let mut node = bone;
        while node != above {
            chain.push(node);
            node = nodes[node]
                .parent
                .expect("the part above is above the bone");
        }
        chain.reverse();
        let rest = turn_of(chain.iter().map(|&index| nodes[index].transform.rotation));
        let mut angles = Self::default();
        for clip in clips {
            let tracks: Vec<_> = chain
                .iter()
                .map(|&index| {
                    let track = clip.as_ref().tracks.get(&nodes[index].bone_path);
                    (index, track.and_then(|track| track.rotation.as_ref()))
                })
                .collect();
            let mut times: Vec<f32> = tracks
                .iter()
                .filter_map(|(_, keys)| *keys)
                .flat_map(|keys| keys.times.iter().copied())
                .collect();
            times.sort_by(f32::total_cmp);
            times.dedup();
            for time in times {
                let rotations = tracks
                    .iter()
                    .map(|&(index, keys)| match keys {
                        Some(keys) => sample_rotation(keys, time),
                        None => Ok(nodes[index].transform.rotation),
                    })
                    .collect::<Result<Vec<Quat>, _>>()?;
                angles.add(rest.inverse() * turn_of(rotations.into_iter()));
            }
        }
        Ok(angles)
    }

    fn add(&mut self, turn: Quat) {
        let turn = if turn.w < 0.0 { -turn } else { turn };
        let axis = turn * Vec3::Y;
        let swing = Vec3::Y.cross(axis).length().atan2(Vec3::Y.dot(axis));
        self.swing = self.swing.max(swing.to_degrees());
        let twist = (2.0 * turn.y.atan2(turn.w)).to_degrees();
        self.twist = [self.twist[0].min(twist), self.twist[1].max(twist)];
        let turn = turn.to_scaled_axis().to_array();
        for (range, degrees) in self.axes.iter_mut().zip(turn.map(f32::to_degrees)) {
            *range = [range[0].min(degrees), range[1].max(degrees)];
        }
    }

    /// The range around each axis, such as `x 0.0 to 35.0, y -30.0 to 0.0, z 0.0 to 0.0`.
    pub fn axes_text(&self) -> String {
        let ranges: Vec<String> = ["x", "y", "z"]
            .iter()
            .zip(self.axes)
            .map(|(axis, [low, high])| format!("{axis} {:.1} to {:.1}", tenths(low), tenths(high)))
            .collect();
        ranges.join(", ")
    }

    /// The `swing_degrees` of the joint: the swing with the margin, from 1 to 180.
    pub fn swing_degrees(&self) -> f32 {
        tenths(self.swing + MARGIN_DEGREES).clamp(1.0, 180.0)
    }

    /// The `twist_degrees` of the joint: the twist with the margin on each side, from -180 to 180.
    pub fn twist_degrees(&self) -> [f32; 2] {
        [
            tenths(self.twist[0] - MARGIN_DEGREES).max(-180.0),
            tenths(self.twist[1] + MARGIN_DEGREES).min(180.0),
        ]
    }
}

/// The rotation of the last node of a chain in the space above its first node, from the local
/// rotations of the nodes, top first.
fn turn_of(rotations: impl Iterator<Item = Quat>) -> Quat {
    rotations.fold(Quat::IDENTITY, |turn, rotation| turn * rotation)
}

/// The angle to a tenth of a degree. The margin is larger than this change.
fn tenths(degrees: f32) -> f32 {
    (degrees * 10.0).round() / 10.0 + 0.0
}
