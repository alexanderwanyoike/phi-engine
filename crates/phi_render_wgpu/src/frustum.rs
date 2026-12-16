// Follows Bevy's Aabb and frustum support radius test (MIT or Apache 2.0).
// See THIRD_PARTY.md. Phi uses WebGPU clip depth and the final projection of each view.
use phi_core::{Mat4, Vec3};
use phi_render::{MeshInstanceDesc, RenderAssets};

pub(crate) struct Bounds {
    centre: Vec3,
    axes: [Vec3; 3],
}

impl Bounds {
    pub(crate) fn for_frame(
        frame: &phi_render::FrameDesc,
        displaces: impl Fn(&MeshInstanceDesc) -> bool,
    ) -> Vec<Option<Self>> {
        frame
            .meshes
            .iter()
            .map(|mesh| {
                // A game vertex hook can move a mesh outside its posed or asset bounds.
                if displaces(mesh) {
                    None
                } else {
                    Self::of(mesh, &frame.assets)
                }
            })
            .collect()
    }

    pub(crate) fn of(mesh: &MeshInstanceDesc, assets: &RenderAssets) -> Option<Self> {
        let (min, max) = mesh.bounds(assets)?;
        let matrix = if mesh.skin.is_some() {
            Mat4::IDENTITY
        } else {
            mesh.transform
        };
        let half = max * 0.5 - min * 0.5;
        Some(Self {
            centre: matrix.transform_point3(min * 0.5 + max * 0.5),
            axes: [
                matrix.x_axis.truncate() * half.x,
                matrix.y_axis.truncate() * half.y,
                matrix.z_axis.truncate() * half.z,
            ],
        })
    }
}

pub(crate) struct Frustum {
    planes: [phi_core::Vec4; 6],
}

impl Frustum {
    pub(crate) fn new(clip: Mat4) -> Self {
        let [x, y, z, w] = [0, 1, 2, 3].map(|row| clip.row(row));
        Self {
            planes: [w + x, w - x, w + y, w - y, z, w - z],
        }
    }

    pub(crate) fn touches(&self, bounds: &Bounds) -> bool {
        !self.planes.iter().any(|plane| {
            let normal = plane.truncate();
            let radius = bounds
                .axes
                .iter()
                .map(|axis| normal.dot(*axis).abs())
                .sum::<f32>();
            let distance = normal.dot(bounds.centre) + plane.w;
            // Leave room for rounding when a corner is on the plane.
            let scale = normal.abs().dot(bounds.centre.abs()) + plane.w.abs() + radius;
            distance + radius < -8.0 * f32::EPSILON * scale
        })
    }
}
