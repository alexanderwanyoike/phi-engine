use phi_render::RenderLevel;

use crate::RenderError;

pub(crate) struct EngineShaders {
    pub(crate) level: RenderLevel,
    pub(crate) bloom: &'static str,
    pub(crate) debug_lines: &'static str,
    pub(crate) fxaa: &'static str,
    pub(crate) background2d: Option<&'static str>,
    pub(crate) shadow_depth: [&'static str; 2],
    pub(crate) pbr3d: [&'static str; 2],
    pub(crate) ao_prepass: Option<[&'static str; 2]>,
    pub(crate) particle: &'static str,
    pub(crate) particle_2d: &'static str,
    pub(crate) postprocess: &'static str,
    pub(crate) sky_cube_filter: &'static str,
    pub(crate) sky: &'static str,
    pub(crate) sprite2d: &'static str,
    pub(crate) sprite_image: &'static str,
    pub(crate) ui_shapes: &'static str,
    pub(crate) ui_image: &'static str,
    pub(crate) ui_scene: &'static str,
    pub(crate) ui_reduced_text: &'static str,
}

impl EngineShaders {
    const FULL: Self = Self {
        level: RenderLevel::Full,
        bloom: include_str!(concat!(env!("OUT_DIR"), "/bloom-full.wgsl")),
        debug_lines: include_str!(concat!(env!("OUT_DIR"), "/debug_lines-full.wgsl")),
        fxaa: include_str!(concat!(env!("OUT_DIR"), "/fxaa-full.wgsl")),
        background2d: None,
        ao_prepass: Some([
            include_str!(concat!(env!("OUT_DIR"), "/ao_prepass-full.wgsl")),
            include_str!(concat!(env!("OUT_DIR"), "/ao_prepass-full-skinned.wgsl")),
        ]),
        pbr3d: [
            include_str!(concat!(env!("OUT_DIR"), "/pbr3d-full.wgsl")),
            include_str!(concat!(env!("OUT_DIR"), "/pbr3d-full-skinned.wgsl")),
        ],
        shadow_depth: [
            include_str!(concat!(env!("OUT_DIR"), "/shadow_depth-full.wgsl")),
            include_str!(concat!(env!("OUT_DIR"), "/shadow_depth-full-skinned.wgsl")),
        ],
        particle: include_str!(concat!(env!("OUT_DIR"), "/particle-full.wgsl")),
        particle_2d: include_str!(concat!(env!("OUT_DIR"), "/particle_2d-full.wgsl")),
        postprocess: include_str!(concat!(env!("OUT_DIR"), "/postprocess-full.wgsl")),
        sky_cube_filter: include_str!(concat!(env!("OUT_DIR"), "/sky_cube_filter-full.wgsl")),
        sky: include_str!(concat!(env!("OUT_DIR"), "/sky-full.wgsl")),
        sprite2d: include_str!(concat!(env!("OUT_DIR"), "/sprite2d-full.wgsl")),
        sprite_image: include_str!(concat!(env!("OUT_DIR"), "/sprite_image-full.wgsl")),
        ui_shapes: include_str!(concat!(env!("OUT_DIR"), "/ui_shapes-full.wgsl")),
        ui_image: include_str!(concat!(env!("OUT_DIR"), "/ui_image-full.wgsl")),
        ui_scene: include_str!(concat!(env!("OUT_DIR"), "/ui_scene-full.wgsl")),
        ui_reduced_text: include_str!(concat!(env!("OUT_DIR"), "/ui_reduced_text-full.wgsl")),
    };
    pub(crate) const STANDARD: Self = Self {
        level: RenderLevel::Standard,
        bloom: include_str!(concat!(env!("OUT_DIR"), "/bloom-standard.wgsl")),
        debug_lines: include_str!(concat!(env!("OUT_DIR"), "/debug_lines-standard.wgsl")),
        fxaa: include_str!(concat!(env!("OUT_DIR"), "/fxaa-standard.wgsl")),
        ao_prepass: None,
        background2d: Some(include_str!(concat!(
            env!("OUT_DIR"),
            "/background2d-standard.wgsl"
        ))),
        pbr3d: [
            include_str!(concat!(env!("OUT_DIR"), "/pbr3d-standard.wgsl")),
            include_str!(concat!(env!("OUT_DIR"), "/pbr3d-standard-skinned.wgsl")),
        ],
        shadow_depth: [
            include_str!(concat!(env!("OUT_DIR"), "/shadow_depth-standard.wgsl")),
            include_str!(concat!(
                env!("OUT_DIR"),
                "/shadow_depth-standard-skinned.wgsl"
            )),
        ],
        particle: include_str!(concat!(env!("OUT_DIR"), "/particle-standard.wgsl")),
        particle_2d: include_str!(concat!(env!("OUT_DIR"), "/particle_2d-standard.wgsl")),
        postprocess: include_str!(concat!(env!("OUT_DIR"), "/postprocess-standard.wgsl")),
        sky_cube_filter: include_str!(concat!(env!("OUT_DIR"), "/sky_cube_filter-standard.wgsl")),
        sky: include_str!(concat!(env!("OUT_DIR"), "/sky-standard.wgsl")),
        sprite2d: include_str!(concat!(env!("OUT_DIR"), "/sprite2d-standard.wgsl")),
        sprite_image: include_str!(concat!(env!("OUT_DIR"), "/sprite_image-standard.wgsl")),
        ui_shapes: include_str!(concat!(env!("OUT_DIR"), "/ui_shapes-standard.wgsl")),
        ui_image: include_str!(concat!(env!("OUT_DIR"), "/ui_image-standard.wgsl")),
        ui_scene: include_str!(concat!(env!("OUT_DIR"), "/ui_scene-standard.wgsl")),
        ui_reduced_text: include_str!(concat!(env!("OUT_DIR"), "/ui_reduced_text-standard.wgsl")),
    };
    pub(crate) fn for_level(level: RenderLevel) -> Result<Self, RenderError> {
        match level {
            RenderLevel::Full => Ok(Self::FULL),
            RenderLevel::Standard => Ok(Self::STANDARD),
            RenderLevel::Basic => Err(RenderError::BasicNotAvailable),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry_points(source: &str) -> Vec<(String, wgpu::naga::ShaderStage)> {
        wgpu::naga::front::wgsl::parse_str(source)
            .unwrap()
            .entry_points
            .into_iter()
            .map(|entry| (entry.name, entry.stage))
            .collect()
    }

    #[test]
    fn material_forward_template_has_only_forward_entry_points() {
        use wgpu::naga::ShaderStage::{Fragment, Vertex};

        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let shaders = EngineShaders::for_level(level).unwrap();
            for source in shaders.pbr3d {
                assert_eq!(
                    entry_points(source),
                    [("vs_main".into(), Vertex), ("fs_main".into(), Fragment)],
                    "{level:?} forward template",
                );
            }
        }
    }

    #[test]
    fn material_depth_template_has_shadow_and_ao_variants() {
        use wgpu::naga::ShaderStage::{Fragment, Vertex};

        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let shaders = EngineShaders::for_level(level).unwrap();
            for source in shaders.shadow_depth {
                assert_eq!(entry_points(source), [("vs_main".into(), Vertex)]);
            }
            match level {
                RenderLevel::Full => {
                    for source in shaders.ao_prepass.unwrap() {
                        assert_eq!(
                            entry_points(source),
                            [
                                ("vs_main".into(), Vertex),
                                ("fs_ao_prepass".into(), Fragment)
                            ],
                        );
                    }
                }
                RenderLevel::Standard => assert!(shaders.ao_prepass.is_none()),
                RenderLevel::Basic => unreachable!(),
            }
        }
    }

    fn called_value_function<'a>(
        module: &'a wgpu::naga::Module,
        function: &wgpu::naga::Function,
        name: &str,
    ) -> Option<&'a wgpu::naga::Function> {
        function.expressions.iter().find_map(|(_, expression)| {
            let wgpu::naga::Expression::CallResult(handle) = expression else {
                return None;
            };
            let callee = &module.functions[*handle];
            if callee.name.as_deref().is_some_and(|n| n.ends_with(name)) {
                Some(callee)
            } else {
                called_value_function(module, callee, name)
            }
        })
    }

    #[test]
    fn material_templates_call_defaults_through_the_hook_shim() {
        use wgpu::naga::ShaderStage::Vertex;

        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let shaders = EngineShaders::for_level(level).unwrap();
            for source in shaders
                .pbr3d
                .into_iter()
                .chain(shaders.shadow_depth)
                .chain(shaders.ao_prepass.into_iter().flatten())
            {
                let module = wgpu::naga::front::wgsl::parse_str(source).unwrap();
                for entry in &module.entry_points {
                    for (hook, expected) in [
                        ("vertex", entry.stage == Vertex),
                        ("surface", entry.name == "fs_main"),
                        ("light", entry.name == "fs_main"),
                    ] {
                        let shim = called_value_function(
                            &module,
                            &entry.function,
                            &format!("hook_{hook}"),
                        );
                        assert_eq!(
                            shim.is_some(),
                            expected,
                            "{level:?} {} calls {hook}",
                            entry.name
                        );
                        let default = format!("default_{hook}");
                        if let Some(shim) = shim {
                            assert!(called_value_function(&module, shim, &default).is_some());
                        } else {
                            assert!(
                                called_value_function(&module, &entry.function, &default).is_none()
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn selects_the_shader_set_for_the_gpu_level() {
        let full = EngineShaders::for_level(RenderLevel::Full).unwrap();
        let standard = EngineShaders::for_level(RenderLevel::Standard).unwrap();
        assert_eq!(full.level, RenderLevel::Full);
        assert_eq!(standard.level, RenderLevel::Standard);
        assert_eq!(
            full.pbr3d[0],
            include_str!(concat!(env!("OUT_DIR"), "/pbr3d-full.wgsl"))
        );
        assert_eq!(
            standard.pbr3d[0],
            include_str!(concat!(env!("OUT_DIR"), "/pbr3d-standard.wgsl"))
        );
        assert!(EngineShaders::for_level(RenderLevel::Basic).is_err());
    }
}
