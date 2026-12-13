use std::collections::BTreeMap;

/// Parameter locations in a validated game shader.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone, PartialEq, Eq)]
pub struct MaterialShaderLayout {
    pub uniform_size: u32,
    pub params: BTreeMap<String, MaterialParamSlot>,
    pub sampler: bool,
}

impl MaterialShaderLayout {
    pub const GROUP: u32 = 3;
    pub const UNIFORM_BINDING: u32 = 10;
    pub const FIRST_TEXTURE_BINDING: u32 = 11;
    pub const TEXTURE_COUNT: usize = 4;
    pub const LAST_TEXTURE_BINDING: u32 =
        Self::FIRST_TEXTURE_BINDING + Self::TEXTURE_COUNT as u32 - 1;
    pub const SAMPLER_BINDING: u32 = 15;
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialParamSlot {
    Uniform {
        offset: u32,
        kind: MaterialUniformType,
    },
    Texture {
        binding: u32,
    },
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialUniformType {
    F32,
    I32,
    U32,
    Vec2,
    Vec3,
    Color,
}
