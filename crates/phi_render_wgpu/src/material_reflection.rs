use std::collections::BTreeSet;

use naga::{AddressSpace, ImageClass, ImageDimension, Scalar, ScalarKind, TypeInner, VectorSize};
use phi_render::{MaterialParamSlot, MaterialShaderLayout, MaterialUniformType};

use crate::pass_3d::MESH_FORWARD_VERTEX;

pub(crate) struct MaterialReflectionError {
    pub(crate) declaration: String,
    pub(crate) message: String,
}

pub(crate) fn active_material_textures(
    module: &naga::Module,
    info: &naga::valid::ModuleInfo,
    fragment: Option<&str>,
) -> [bool; MaterialShaderLayout::TEXTURE_COUNT] {
    let mut slots = [false; MaterialShaderLayout::TEXTURE_COUNT];
    for (handle, variable) in module.global_variables.iter() {
        let Some(binding) = variable.binding else {
            continue;
        };
        if binding.group == MaterialShaderLayout::GROUP
            && (MaterialShaderLayout::FIRST_TEXTURE_BINDING
                ..=MaterialShaderLayout::LAST_TEXTURE_BINDING)
                .contains(&binding.binding)
        {
            let index = (binding.binding - MaterialShaderLayout::FIRST_TEXTURE_BINDING) as usize;
            slots[index] = module
                .entry_points
                .iter()
                .enumerate()
                .any(|(index, entry)| {
                    let selected = match entry.stage {
                        naga::ShaderStage::Vertex => entry.name == MESH_FORWARD_VERTEX,
                        naga::ShaderStage::Fragment => fragment == Some(entry.name.as_str()),
                        _ => false,
                    };
                    selected && !info.get_entry_point(index)[handle].is_empty()
                });
        }
    }
    slots
}

pub(crate) fn material_layout<'a>(
    module: &naga::Module,
    source_name: impl Fn(&str) -> Option<&'a str>,
) -> Result<MaterialShaderLayout, MaterialReflectionError> {
    let mut layout = MaterialShaderLayout::default();
    let mut bindings = BTreeSet::new();
    for (_, variable) in module.global_variables.iter() {
        let Some(binding) = variable.binding else {
            continue;
        };
        let Some(declaration) = variable.name.as_deref().and_then(&source_name) else {
            continue;
        };
        let error = |message| MaterialReflectionError {
            declaration: declaration.to_owned(),
            message,
        };
        if binding.group != MaterialShaderLayout::GROUP {
            return Err(error("game bindings use group 3".to_owned()));
        }
        if !bindings.insert(binding.binding) {
            return Err(error(format!(
                "binding {} is used more than once",
                binding.binding
            )));
        }
        let ty = &module.types[variable.ty].inner;
        match binding.binding {
            MaterialShaderLayout::UNIFORM_BINDING => {
                let TypeInner::Struct { members, span } = ty else {
                    return Err(error("binding 10 needs a uniform struct".to_owned()));
                };
                if variable.space != AddressSpace::Uniform {
                    return Err(error("binding 10 needs a uniform struct".to_owned()));
                }
                layout.uniform_size = span
                    .checked_next_multiple_of(16)
                    .ok_or_else(|| error("the material uniform buffer is too large".to_owned()))?;
                for member in members {
                    let name = parameter_name(member.name.as_deref().unwrap_or_default());
                    let kind = uniform_type(&module.types[member.ty].inner).ok_or_else(|| {
                        error(format!("parameter {name:?} needs f32, i32, u32, vec2<f32>, vec3<f32> or vec4<f32>"))
                    })?;
                    let slot = MaterialParamSlot::Uniform {
                        offset: member.offset,
                        kind,
                    };
                    add_parameter(&mut layout, name, slot).map_err(error)?;
                }
            }
            binding @ MaterialShaderLayout::FIRST_TEXTURE_BINDING
                ..=MaterialShaderLayout::LAST_TEXTURE_BINDING => {
                if !matches!(
                    ty,
                    TypeInner::Image {
                        dim: ImageDimension::D2,
                        arrayed: false,
                        class: ImageClass::Sampled {
                            kind: ScalarKind::Float,
                            multi: false
                        },
                    }
                ) {
                    return Err(error(format!("binding {binding} needs texture_2d<f32>")));
                }
                let name = parameter_name(declaration);
                add_parameter(&mut layout, name, MaterialParamSlot::Texture { binding })
                    .map_err(error)?;
            }
            MaterialShaderLayout::SAMPLER_BINDING => {
                if !matches!(ty, TypeInner::Sampler { comparison: false }) {
                    return Err(error("binding 15 needs a sampler".to_owned()));
                }
                layout.sampler = true;
            }
            slot if matches!(ty, TypeInner::Image { .. }) => {
                return Err(error(format!("a material has at most 4 texture parameters (bindings 11 to 14). It uses binding {slot}")));
            }
            slot => {
                return Err(error(format!(
                    "game bindings use slots 10 to 15. The shader uses binding {slot}"
                )))
            }
        }
    }
    Ok(layout)
}

fn uniform_type(ty: &TypeInner) -> Option<MaterialUniformType> {
    let kind = match *ty {
        TypeInner::Scalar(Scalar {
            kind: ScalarKind::Float,
            width: 4,
        }) => MaterialUniformType::F32,
        TypeInner::Scalar(Scalar {
            kind: ScalarKind::Sint,
            width: 4,
        }) => MaterialUniformType::I32,
        TypeInner::Scalar(Scalar {
            kind: ScalarKind::Uint,
            width: 4,
        }) => MaterialUniformType::U32,
        TypeInner::Vector {
            size,
            scalar:
                Scalar {
                    kind: ScalarKind::Float,
                    width: 4,
                },
        } => match size {
            VectorSize::Bi => MaterialUniformType::Vec2,
            VectorSize::Tri => MaterialUniformType::Vec3,
            VectorSize::Quad => MaterialUniformType::Color,
        },
        _ => return None,
    };
    Some(kind)
}

fn parameter_name(name: &str) -> String {
    let mut words = name.split('_').filter(|word| !word.is_empty());
    let mut name = words.next().unwrap_or_default().to_owned();
    for word in words {
        let mut characters = word.chars();
        if let Some(first) = characters.next() {
            name.extend(first.to_uppercase());
            name.push_str(characters.as_str());
        }
    }
    name
}

fn add_parameter(
    layout: &mut MaterialShaderLayout,
    name: String,
    slot: MaterialParamSlot,
) -> Result<(), String> {
    match layout.params.entry(name) {
        std::collections::btree_map::Entry::Vacant(entry) => {
            entry.insert(slot);
            Ok(())
        }
        std::collections::btree_map::Entry::Occupied(entry) => Err(format!(
            "more than one parameter uses the name {:?}",
            entry.key()
        )),
    }
}
