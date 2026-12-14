use std::collections::BTreeMap;

use phi_render::{MaterialParamSlot, MaterialUniformType};

use super::super::game_material_values::{MaterialParamError, PackedMaterialParams};
use super::*;

pub(super) struct PassParameters;

impl PassParameters {
    pub(super) fn defaults(
        asset: &GameMaterial,
        sets: &PassPipelines,
        targets: &[RenderTextureDesc],
    ) -> Result<Vec<PackedMaterialParams>, ShaderError> {
        let mut names = BTreeMap::new();
        for ((source, _), set) in shader_keys(asset).zip(sets) {
            for (name, slot) in &set.parameters.params {
                let kind = ParameterType::from(*slot);
                let (previous, path) = names.entry(name).or_insert((kind, source.path()));
                if *previous != kind {
                    return Err(ShaderError::at_file(
                        asset.path(),
                        format!(
                            "{name:?} is {previous} in {path} and {kind} in {}",
                            source.path()
                        ),
                    ));
                }
            }
        }
        let error =
            |error: MaterialParamError| ShaderError::at_file(asset.path(), error.to_string());
        validate_names(sets, asset.params()).map_err(error)?;
        sets.iter()
            .map(|set| {
                PackedMaterialParams::defaults(asset.params(), &set.parameters, targets)
                    .map_err(error)
            })
            .collect()
    }

    pub(super) fn overrides(
        sets: &PassPipelines,
        defaults: &PassValues,
        values: &MaterialParams<TextureLink>,
    ) -> Result<Vec<PackedMaterialParams>, MaterialParamError> {
        validate_names(sets, values)?;
        sets.iter()
            .zip(defaults)
            .map(|(set, default)| {
                default
                    .packed
                    .clone()
                    .with_overrides(&set.parameters, values)
            })
            .collect()
    }
}

fn validate_names<T>(
    sets: &PassPipelines,
    values: &MaterialParams<T>,
) -> Result<(), MaterialParamError> {
    for name in values.keys() {
        if !sets
            .iter()
            .any(|set| set.parameters.params.contains_key(name))
        {
            let names: std::collections::BTreeSet<_> = sets
                .iter()
                .flat_map(|set| set.parameters.params.keys().map(String::as_str))
                .collect();
            return Err(MaterialParamError::Unknown {
                name: name.clone(),
                known: names.into_iter().collect::<Vec<_>>().join(", "),
            });
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ParameterType {
    Texture,
    Uniform(MaterialUniformType),
}

impl From<MaterialParamSlot> for ParameterType {
    fn from(slot: MaterialParamSlot) -> Self {
        match slot {
            MaterialParamSlot::Texture { .. } => Self::Texture,
            MaterialParamSlot::Uniform { kind, .. } => Self::Uniform(kind),
        }
    }
}

impl std::fmt::Display for ParameterType {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use MaterialUniformType as Kind;
        formatter.write_str(match self {
            Self::Texture => "texture_2d<f32>",
            Self::Uniform(kind) => match kind {
                Kind::F32 => "f32",
                Kind::I32 => "i32",
                Kind::U32 => "u32",
                Kind::Vec2 => "vec2<f32>",
                Kind::Vec3 => "vec3<f32>",
                Kind::Color => "vec4<f32>",
            },
        })
    }
}
