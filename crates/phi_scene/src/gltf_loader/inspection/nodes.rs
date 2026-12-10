use glam::DAffine3;
use phi_asset::{AssetError, AssetPath};
use phi_core::Transform3D;

use crate::gltf_loader::animations::SourceHierarchy;
use crate::gltf_loader::{invalid, node_transform};
use crate::ModelBoneReport;

pub(super) struct SourceNodes {
    pub reports: Vec<ModelBoneReport>,
    pub paths: Vec<Vec<usize>>,
    transforms: Vec<Transform3D>,
    pub hierarchy: SourceHierarchy,
}

impl SourceNodes {
    pub fn read(file: &gltf::Gltf, path: &AssetPath) -> Result<Self, AssetError> {
        let hierarchy = SourceHierarchy::new(file);
        let mut reports = Vec::new();
        let mut paths = Vec::new();
        let mut transforms = Vec::new();
        for node in file.nodes() {
            let index = node.index();
            let indices = hierarchy
                .path_indices(index)
                .map_err(|error| invalid(path, error))?;
            let transform = node_transform::read(node.transform())
                .map_err(|error| invalid(path, format!("Node{index}: {error}")))?;
            let parent = indices.iter().rev().nth(1).copied();
            reports.push(ModelBoneReport {
                index,
                name: hierarchy.name(index).to_owned(),
                parent,
            });
            paths.push(indices);
            transforms.push(transform);
        }
        Ok(Self {
            reports,
            paths,
            transforms,
            hierarchy,
        })
    }

    pub fn world(
        &self,
        index: usize,
        mut transform: impl FnMut(usize, Transform3D) -> Result<Transform3D, String>,
    ) -> Result<DAffine3, String> {
        let mut world = DAffine3::IDENTITY;
        for &node in &self.paths[index] {
            let local = transform(node, self.transforms[node])?;
            world *= DAffine3::from_scale_rotation_translation(
                local.scale.as_dvec3(),
                local.rotation.as_dquat(),
                local.position.as_dvec3(),
            );
        }
        if !world.is_finite() {
            return Err(format!("Node{index} has a nonfinite world transform"));
        }
        Ok(world)
    }

    pub fn local_scale(&self, index: usize) -> [f64; 3] {
        self.transforms[index].scale.as_dvec3().to_array()
    }

    pub fn world_scale(&self, index: usize) -> Result<[f64; 3], String> {
        let world = self.world(index, |_, transform| Ok(transform))?;
        let axes = world.matrix3;
        let mut scale = [
            axes.x_axis.length(),
            axes.y_axis.length(),
            axes.z_axis.length(),
        ];
        if axes.determinant() < 0.0 {
            scale[0] = -scale[0];
        }
        if scale.iter().any(|value| !value.is_finite()) {
            return Err(format!("Node{index} has a nonfinite world scale"));
        }
        Ok(scale)
    }
}
