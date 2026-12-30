/// Present when the project turns on the cloth plugin. The checks of a physics rig read it,
/// because `phi_scene` cannot depend on `phi_cloth` (ADR 0026).
#[derive(Debug, Clone, Copy, Default)]
pub struct ClothEnabled;
