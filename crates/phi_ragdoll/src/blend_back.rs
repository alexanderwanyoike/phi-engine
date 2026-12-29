use phi_core::{Entity, Mat4, Time, Transform3D, Vec3, World};
use phi_scene::{ancestors, world_transform_3d, BlendBack, BlendFrom, ClipPose, RigPart};

use crate::limp_pose::LimpPose;

/// The parts with no part above them that took their kept pose from physics in this fixed step,
/// with that world pose. The picture of their first blend step needs it after the physics step.
#[derive(Debug, Default)]
pub(crate) struct FirstBlendSteps(pub Vec<(Entity, Transform3D)>);

/// Writes the pose of each part that blends back to its clip: a mix of its kept pose and its clip
/// pose, in the space of the part above. This space keeps the length of the limbs. At the end of
/// the blend, the animation owns the bone again.
pub(crate) fn blend_back(world: &mut World) {
    let dt = world
        .get_resource::<Time>()
        .map_or(0.0, |time| time.fixed_dt);
    let parts: Vec<(Entity, BlendBack)> = world
        .query::<BlendBack>()
        .into_iter()
        .map(|(part, blend)| (part, *blend))
        .collect();
    // All kept poses come before the first write, because a part keeps its pose in the space of
    // the part above as the last physics step left it.
    let steps: Vec<BlendStep> = parts
        .into_iter()
        .filter_map(|(part, blend)| BlendStep::of(world, part, blend, dt))
        .collect();
    let mut first_steps = Vec::new();
    for step in steps {
        world.remove_component::<LimpPose>(step.part);
        let Some(kept) = step.kept else {
            world.insert_component(step.part, step.clip);
            world.remove_component::<ClipPose>(step.part);
            world.remove_component::<BlendBack>(step.part);
            continue;
        };
        if let Some(shown) = step.shown {
            first_steps.push((step.part, shown));
        }
        let (_, kept_rotation, kept_position) = kept.to_scale_rotation_translation();
        let (clip_scale, clip_rotation, clip_position) =
            (step.chain * matrix(step.clip)).to_scale_rotation_translation();
        let mixed = Mat4::from_scale_rotation_translation(
            clip_scale,
            kept_rotation.slerp(clip_rotation, step.weight),
            kept_position.lerp(clip_position, step.weight),
        );
        let (_, rotation, position) =
            (step.chain.inverse() * mixed).to_scale_rotation_translation();
        world.insert_component(
            step.part,
            Transform3D {
                position,
                rotation: rotation.normalize(),
                scale: step.scale,
            },
        );
        let blend = BlendBack {
            elapsed: step.blend.elapsed + dt,
            from: BlendFrom::Kept(transform(kept)),
            ..step.blend
        };
        world.insert_component(step.part, blend);
    }
    if !first_steps.is_empty() {
        world
            .resource_or_default::<FirstBlendSteps>()
            .0
            .extend(first_steps);
    }
}

/// One step of the blend of a part.
struct BlendStep {
    part: Entity,
    blend: BlendBack,
    clip: Transform3D,
    scale: Vec3,
    chain: Mat4,
    weight: f32,
    /// The pose to blend from, in the space of the blend. `None` at the end of the blend.
    kept: Option<Mat4>,
    /// The world pose from physics of a part with no part above, in its first blend step.
    shown: Option<Transform3D>,
}

impl BlendStep {
    fn of(world: &World, part: Entity, blend: BlendBack, dt: f32) -> Option<Self> {
        let ClipPose(clip) = *world.get_component::<ClipPose>(part)?;
        let local = *world.get_component::<Transform3D>(part)?;
        let weight = if blend.duration > 0.0 {
            ((blend.elapsed + dt) / blend.duration).min(1.0)
        } else {
            1.0
        };
        let space = BlendSpace::of(world, part);
        let mut shown = None;
        let kept = (weight < 1.0).then(|| match blend.from {
            BlendFrom::Kept(kept) => matrix(kept),
            BlendFrom::Physics => match space.kept_from_physics(world, part) {
                Some((kept, world_pose)) => {
                    shown = space.above.is_none().then_some(world_pose);
                    kept
                }
                None => space.chain * matrix(local),
            },
            BlendFrom::Now => space.chain * matrix(local),
        });
        Some(Self {
            part,
            blend,
            clip,
            scale: local.scale,
            chain: space.chain,
            weight,
            kept,
            shown,
        })
    }
}

/// The space of the blend of a part: the part above it, or the parent bone if it has none.
struct BlendSpace {
    above: Option<Entity>,
    /// The pose of the parent bone of the part in that space, from the bones between them.
    chain: Mat4,
}

impl BlendSpace {
    fn of(world: &World, part: Entity) -> Self {
        let model = world.get_component::<RigPart>(part).map(|part| part.model);
        let mut chain = Mat4::IDENTITY;
        let mut above = None;
        for bone in ancestors(world, part) {
            if Some(bone) == model {
                break;
            }
            if world
                .get_component::<RigPart>(bone)
                .is_some_and(|part| Some(part.model) == model)
            {
                above = Some(bone);
                break;
            }
            let local = world
                .get_component::<Transform3D>(bone)
                .copied()
                .unwrap_or_default();
            chain = matrix(local) * chain;
        }
        match above {
            Some(_) => Self { above, chain },
            None => Self {
                above,
                chain: Mat4::IDENTITY,
            },
        }
    }

    /// The pose of the last physics step in this space, and in the world.
    fn kept_from_physics(&self, world: &World, part: Entity) -> Option<(Mat4, Transform3D)> {
        let LimpPose(pose) = *world.get_component::<LimpPose>(part)?;
        let space = match self.above {
            Some(above) => world
                .get_component::<LimpPose>(above)
                .map(|LimpPose(pose)| matrix(*pose))
                .or_else(|| world_matrix(world, above))?,
            None => match ancestors(world, part).next() {
                Some(parent) => world_matrix(world, parent)?,
                None => Mat4::IDENTITY,
            },
        };
        Some((space.inverse() * matrix(pose), pose))
    }
}

fn world_matrix(world: &World, entity: Entity) -> Option<Mat4> {
    world_transform_3d(world, entity).map(|global| Mat4::from(global.0))
}

pub(crate) fn matrix(pose: Transform3D) -> Mat4 {
    Mat4::from_scale_rotation_translation(pose.scale, pose.rotation, pose.position)
}

fn transform(matrix: Mat4) -> Transform3D {
    let (scale, rotation, position) = matrix.to_scale_rotation_translation();
    Transform3D {
        position,
        rotation: rotation.normalize(),
        scale,
    }
}
