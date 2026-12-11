use glam::Vec3;

/// A triangle mesh in local model coordinates.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uv0: Option<Vec<[f32; 2]>>,
    pub uv1: Option<Vec<[f32; 2]>>,
    pub tangents: Option<Vec<[f32; 4]>>,
    /// Linear RGBA from glTF COLOR_0, if present.
    pub colors: Option<Vec<[f32; 4]>>,
    pub indices: Vec<u32>,
    pub joints: Option<Vec<[u16; 4]>>,
    pub weights: Option<Vec<[f32; 4]>>,
    pub joint_boxes: Vec<(u16, (Vec3, Vec3))>,
    pub bounds: (Vec3, Vec3),
}
