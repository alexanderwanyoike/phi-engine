use std::{fs, path::Path};

use wgpu::naga;

#[test]
fn engine_shader_variants_are_valid_wgsl() {
    let output = env!("OUT_DIR");
    for level in ["full", "standard"] {
        for shader in [
            "bloom",
            "fxaa",
            "pbr3d",
            "shadow_depth",
            "postprocess",
            "sky3d",
            "sprite2d",
            "ui_shapes",
        ]
        .into_iter()
        .chain((level == "standard").then_some("background2d"))
        .chain((level == "full").then_some("ao_prepass"))
        {
            let path = Path::new(output).join(format!("{shader}-{level}.wgsl"));
            let source = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            let module = naga::front::wgsl::parse_str(&source)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        }
    }
}

#[test]
fn sprite_shader_variants_accept_shared_hot_core_values() {
    let constants = [("0".to_owned(), 1.5), ("1".to_owned(), 0.25)]
        .into_iter()
        .collect();
    for level in ["full", "standard"] {
        let path = Path::new(env!("OUT_DIR")).join(format!("sprite2d-{level}.wgsl"));
        let source = fs::read_to_string(&path).expect("generated sprite shader");
        let module = naga::front::wgsl::parse_str(&source).expect("valid sprite WGSL");
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module)
        .expect("valid sprite shader");
        naga::back::pipeline_constants::process_overrides(
            &module,
            &info,
            Some((naga::ShaderStage::Fragment, "fs_main")),
            &constants,
        )
        .unwrap_or_else(|error| panic!("{level} sprite hot-core values: {error}"));
    }
}

#[test]
fn the_skinned_shader_joint_binding_fits_webgl2_and_uses_storage_on_full() {
    for level in ["full", "standard"] {
        for shader in ["pbr3d", "shadow_depth"]
            .into_iter()
            .chain((level == "full").then_some("ao_prepass"))
        {
            let path = Path::new(env!("OUT_DIR")).join(format!("{shader}-{level}-skinned.wgsl"));
            let source = fs::read_to_string(&path).expect("generated skinned shader");
            let module = naga::front::wgsl::parse_str(&source).expect("valid skinned WGSL");
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .expect("valid skinned shader");
            let (_, binding) = module
                .global_variables
                .iter()
                .find(|(_, v)| {
                    v.binding
                        .as_ref()
                        .is_some_and(|b| b.group == 0 && b.binding == 5)
                })
                .expect("group 0 joint binding");
            if level == "standard" {
                assert_eq!(binding.space, naga::AddressSpace::Uniform);
                assert_eq!(
                    module.types[binding.ty].inner.size(module.to_ctx()),
                    16 * 1024
                );
            } else {
                assert_eq!(
                    binding.space,
                    naga::AddressSpace::Storage {
                        access: naga::StorageAccess::LOAD
                    }
                );
            }
        }
    }
}

fn vertex_attribute_type(
    module: &naga::Module,
    ty: naga::Handle<naga::Type>,
    location: u32,
) -> Option<&naga::TypeInner> {
    let naga::TypeInner::Struct { members, .. } = &module.types[ty].inner else {
        panic!("Expected a vertex input struct");
    };
    members.iter().find_map(|member| {
        matches!(member.binding.as_ref(), Some(naga::Binding::Location { location: slot, .. }) if *slot == location)
            .then_some(&module.types[member.ty].inner)
    })
}

#[test]
fn material_vertex_attributes_fit_the_webgl2_layout() {
    let float4 = naga::TypeInner::Vector {
        size: naga::VectorSize::Quad,
        scalar: naga::Scalar {
            kind: naga::ScalarKind::Float,
            width: 4,
        },
    };
    let uint4 = naga::TypeInner::Vector {
        size: naga::VectorSize::Quad,
        scalar: naga::Scalar {
            kind: naga::ScalarKind::Uint,
            width: 4,
        },
    };
    for level in ["full", "standard"] {
        let path = Path::new(env!("OUT_DIR")).join(format!("pbr3d-{level}-skinned.wgsl"));
        let source = fs::read_to_string(path).unwrap();
        let module = naga::front::wgsl::parse_str(&source).unwrap();
        let entry = module
            .entry_points
            .iter()
            .find(|entry| entry.stage == naga::ShaderStage::Vertex)
            .unwrap();
        let mesh = entry.function.arguments[0].ty;
        let instance = entry.function.arguments[1].ty;
        assert_eq!(vertex_attribute_type(&module, mesh, 10), Some(&float4));
        assert_eq!(vertex_attribute_type(&module, mesh, 11), Some(&float4));
        assert_eq!(vertex_attribute_type(&module, instance, 10), None);
        assert_eq!(vertex_attribute_type(&module, instance, 13), Some(&uint4));
        assert_eq!(vertex_attribute_type(&module, mesh, 14), Some(&uint4));
        assert_eq!(vertex_attribute_type(&module, mesh, 15), Some(&float4));
    }
}
