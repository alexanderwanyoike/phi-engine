use std::collections::BTreeMap;

/// Parameter locations in a validated game shader.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MaterialShaderLayout {
    pub uniform_size: u32,
    pub params: BTreeMap<String, MaterialParamSlot>,
    pub sampler: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialParamSlot {
    Uniform {
        offset: u32,
        kind: MaterialUniformType,
    },
    Texture {
        binding: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialUniformType {
    F32,
    I32,
    U32,
    Vec2,
    Vec3,
    Color,
}
