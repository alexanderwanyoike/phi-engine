use crate::{ambient_occlusion::AoPass, shadow_pass::ShadowPass};

pub(crate) struct LightingBindings {
    pub(crate) layout: wgpu::BindGroupLayout,
    pub(crate) group: wgpu::BindGroup,
    pub(crate) texture_group: wgpu::BindGroup,
    atlas: wgpu::TextureView,
    visibility: Option<wgpu::TextureView>,
}

impl LightingBindings {
    pub(crate) fn new(device: &wgpu::Device, shadows: &ShadowPass, ao: Option<&AoPass>) -> Self {
        let entries: Vec<_> = ShadowPass::sample_layout_entries()
            .into_iter()
            .chain(ao.map(|_| AoPass::sample_layout_entry()))
            .collect();
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_lighting_layout"),
            entries: &entries,
        });
        let visibility = ao.map(AoPass::sample_view);
        let group = sample_group(device, &layout, shadows, visibility);
        let texture_group = ao.map_or_else(
            || group.clone(),
            |ao| sample_group(device, &layout, shadows, Some(ao.fallback_view())),
        );
        Self {
            layout,
            group,
            texture_group,
            atlas: shadows.atlas().clone(),
            visibility: visibility.cloned(),
        }
    }

    pub(crate) fn refresh(
        &mut self,
        device: &wgpu::Device,
        shadows: &ShadowPass,
        ao: Option<&AoPass>,
    ) {
        let visibility = ao.map(AoPass::sample_view);
        let atlas_changed = &self.atlas != shadows.atlas();
        if atlas_changed || self.visibility.as_ref() != visibility {
            self.group = sample_group(device, &self.layout, shadows, visibility);
            self.atlas = shadows.atlas().clone();
            self.visibility = visibility.cloned();
            if atlas_changed {
                self.texture_group = ao.map_or_else(
                    || self.group.clone(),
                    |ao| sample_group(device, &self.layout, shadows, Some(ao.fallback_view())),
                );
            }
        }
    }
}

fn sample_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    shadows: &ShadowPass,
    visibility: Option<&wgpu::TextureView>,
) -> wgpu::BindGroup {
    let entries: Vec<_> = shadows
        .sample_entries()
        .into_iter()
        .chain(visibility.map(|view| wgpu::BindGroupEntry {
            binding: 3,
            resource: wgpu::BindingResource::TextureView(view),
        }))
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("phi_lighting_group"),
        layout,
        entries: &entries,
    })
}
