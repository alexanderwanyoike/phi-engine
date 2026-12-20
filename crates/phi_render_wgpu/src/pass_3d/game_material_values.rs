use phi_render::{MaterialParamSlot, MaterialShaderLayout, MaterialUniformType, RenderTextureDesc};
use phi_scene::{
    MaterialParamValue, MaterialParams, TextureFileLink, TextureLink, TextureLinkError,
};

use phi_asset::Handle;
use phi_scene::Image;
use wgpu::util::DeviceExt;

use crate::material_bindings::{MaterialMaps, MAP_COUNT};

pub(crate) struct GameMaterialGpuParams {
    pub(crate) packed: PackedMaterialParams,
    pub(crate) uniform: Option<wgpu::Buffer>,
}

impl GameMaterialGpuParams {
    pub(crate) fn new(device: &wgpu::Device, packed: PackedMaterialParams) -> Self {
        let uniform = (!packed.uniform.is_empty()).then(|| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("phi_game_material_params"),
                contents: &packed.uniform,
                usage: wgpu::BufferUsages::UNIFORM,
            })
        });
        Self { packed, uniform }
    }
}

pub(crate) fn material_bind_group_layout(
    device: &wgpu::Device,
    layout: &MaterialShaderLayout,
) -> Option<wgpu::BindGroupLayout> {
    let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty,
        count: None,
    };
    let mut entries = Vec::from(MaterialMaps::layout_entries());
    if layout.uniform_size > 0 {
        entries.push(entry(
            MaterialShaderLayout::UNIFORM_BINDING,
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: wgpu::BufferSize::new(u64::from(layout.uniform_size)),
            },
        ));
    }
    entries.extend(layout.params.values().filter_map(|slot| {
        let MaterialParamSlot::Texture { binding } = *slot else {
            return None;
        };
        Some(entry(
            binding,
            wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
        ))
    }));
    if layout.sampler {
        entries.push(entry(
            MaterialShaderLayout::SAMPLER_BINDING,
            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        ));
    }
    (entries.len() > 2 * MAP_COUNT).then(|| {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_game_material_layout"),
            entries: &entries,
        })
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PackedMaterialParams {
    pub(crate) uniform: Vec<u8>,
    pub(crate) textures: [Option<TextureLink>; MaterialShaderLayout::TEXTURE_COUNT],
}

impl PackedMaterialParams {
    pub(crate) fn defaults(
        values: &MaterialParams<TextureFileLink<Handle<Image>>>,
        layout: &MaterialShaderLayout,
        targets: &[RenderTextureDesc],
    ) -> Result<Self, MaterialParamError> {
        let mut packed = Self {
            uniform: vec![0; layout.uniform_size as usize],
            textures: [None; MaterialShaderLayout::TEXTURE_COUNT],
        };
        packed.apply(layout, values, |link| match link {
            TextureFileLink::Image(handle) => Ok(TextureLink::Image(*handle)),
            TextureFileLink::Render(name) => targets
                .iter()
                .find(|target| target.name == name.render_texture)
                .map(|target| TextureLink::Render(target.id))
                .ok_or_else(|| TextureLinkError::UnknownName {
                    name: name.render_texture.clone(),
                    known: targets.iter().map(|target| target.name.clone()).collect(),
                }),
        })?;
        Ok(packed)
    }

    pub(crate) fn with_overrides(
        mut self,
        layout: &MaterialShaderLayout,
        values: &MaterialParams<TextureLink>,
    ) -> Result<Self, MaterialParamError> {
        self.apply(layout, values, |link| Ok(*link))?;
        Ok(self)
    }

    fn apply<T>(
        &mut self,
        layout: &MaterialShaderLayout,
        values: &MaterialParams<T>,
        texture: impl Fn(&T) -> Result<TextureLink, TextureLinkError>,
    ) -> Result<(), MaterialParamError> {
        for (name, value) in values {
            // Names are checked against all passes before packing each shader's subset.
            let Some(slot) = layout.params.get(name) else {
                continue;
            };
            match *slot {
                MaterialParamSlot::Uniform { offset, kind } => {
                    write_uniform(&mut self.uniform[offset as usize..], kind, value).ok_or_else(
                        || MaterialParamError::WrongType {
                            name: name.clone(),
                            expected: expected_type(kind),
                        },
                    )?;
                }
                MaterialParamSlot::Texture { binding } => {
                    let value = value
                        .texture()
                        .ok_or_else(|| MaterialParamError::WrongType {
                            name: name.clone(),
                            expected: "an image path or render texture name",
                        })?;
                    let index = (binding - MaterialShaderLayout::FIRST_TEXTURE_BINDING) as usize;
                    self.textures[index] =
                        Some(
                            texture(value).map_err(|source| MaterialParamError::Texture {
                                name: name.clone(),
                                source,
                            })?,
                        );
                }
            }
        }
        Ok(())
    }
}

/// Checks that a shader of `layouts` has each name of `values`.
pub(crate) fn check_names<'a, T>(
    layouts: impl Iterator<Item = &'a MaterialShaderLayout> + Clone,
    values: &MaterialParams<T>,
) -> Result<(), MaterialParamError> {
    for name in values.keys() {
        if !layouts
            .clone()
            .any(|layout| layout.params.contains_key(name))
        {
            let names: std::collections::BTreeSet<_> = layouts
                .flat_map(|layout| layout.params.keys().map(String::as_str))
                .collect();
            return Err(MaterialParamError::Unknown {
                name: name.clone(),
                known: names.into_iter().collect::<Vec<_>>().join(", "),
            });
        }
    }
    Ok(())
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum MaterialParamError {
    #[error("no shader of this material has a parameter {name:?}. Its parameters are {known}")]
    Unknown { name: String, known: String },
    #[error("parameter {name:?} needs {expected}")]
    WrongType {
        name: String,
        expected: &'static str,
    },
    #[error("parameter {name:?}: {source}")]
    Texture {
        name: String,
        source: TextureLinkError,
    },
}

fn write_uniform<T>(
    output: &mut [u8],
    kind: MaterialUniformType,
    value: &MaterialParamValue<T>,
) -> Option<()> {
    use MaterialParamValue as Value;
    use MaterialUniformType as Kind;
    match (kind, value) {
        (Kind::F32, Value::Number(value)) => write_floats(output, [value.as_f64()?]),
        (Kind::I32, Value::Number(value)) => {
            let value = i32::try_from(value.as_i64()?).ok()?;
            output[..4].copy_from_slice(&value.to_le_bytes());
            Some(())
        }
        (Kind::U32, Value::Number(value)) => {
            let value = u32::try_from(value.as_u64()?).ok()?;
            output[..4].copy_from_slice(&value.to_le_bytes());
            Some(())
        }
        (Kind::Vec2, Value::Vec2(value)) => write_floats(output, *value),
        (Kind::Vec3, Value::Vec3(value)) => write_floats(output, *value),
        (Kind::Color, Value::Color(value)) => write_floats(output, *value),
        _ => None,
    }
}

fn write_floats<const N: usize>(output: &mut [u8], input: [f64; N]) -> Option<()> {
    for (slot, value) in output[..N * 4].chunks_exact_mut(4).zip(input) {
        let value = value as f32;
        if !value.is_finite() {
            return None;
        }
        slot.copy_from_slice(&value.to_le_bytes());
    }
    Some(())
}

fn expected_type(kind: MaterialUniformType) -> &'static str {
    match kind {
        MaterialUniformType::F32 => "a finite f32 value",
        MaterialUniformType::I32 => "an i32 integer",
        MaterialUniformType::U32 => "a u32 integer",
        MaterialUniformType::Vec2 => "two finite f32 values",
        MaterialUniformType::Vec3 => "three finite f32 values",
        MaterialUniformType::Color => "four finite colour values",
    }
}
