use super::Scene3DUniform;

#[test]
fn the_scene_uniform_has_the_size_of_the_shader_struct() {
    let module = wgpu::naga::front::wgsl::parse_str(include_str!(concat!(
        env!("OUT_DIR"),
        "/pbr3d-standard.wgsl"
    )))
    .expect("the 3D shader parses");
    let (_, scene) = module
        .global_variables
        .iter()
        .find(|(_, variable)| {
            variable
                .binding
                .as_ref()
                .is_some_and(|binding| binding.group == 0 && binding.binding == 0)
        })
        .expect("the 3D shader has the scene uniform");
    let size = module.types[scene.ty].inner.size(module.to_ctx());
    assert_eq!(size as usize, std::mem::size_of::<Scene3DUniform>());
}
