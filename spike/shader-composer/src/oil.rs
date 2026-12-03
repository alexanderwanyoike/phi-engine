//! Composition with naga_oil. The build script and the run-time path share this file.
use std::collections::HashMap;

use naga::valid::{Capabilities, ValidationFlags, Validator};
use naga_oil::compose::{
    ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderDefValue, ShaderLanguage,
    ShaderType,
};

pub struct Source<'a> {
    pub path: &'a str,
    pub text: &'a str,
}

pub fn compose_module(lighting: &Source, pbr: &Source, full: bool) -> Result<naga::Module, String> {
    let mut composer = Composer::default();
    let mut defs = HashMap::new();
    if full {
        defs.insert("FULL_LEVEL".to_string(), ShaderDefValue::Bool(true));
    }
    let added = composer.add_composable_module(ComposableModuleDescriptor {
            source: lighting.text,
            file_path: lighting.path,
            language: ShaderLanguage::Wgsl,
            shader_defs: defs.clone(),
            ..Default::default()
        })
        .map(|_| ());
    added.map_err(|e| e.emit_to_string(&composer))?;
    let made = composer.make_naga_module(NagaModuleDescriptor {
            source: pbr.text,
            file_path: pbr.path,
            shader_type: ShaderType::Wgsl,
            shader_defs: defs,
            ..Default::default()
        });
    made.map_err(|e| e.emit_to_string(&composer))
}

pub fn compose_wgsl(lighting: &Source, pbr: &Source, full: bool) -> Result<String, String> {
    let module = compose_module(lighting, pbr, full)?;
    let info = Validator::new(ValidationFlags::all(), Capabilities::all())
        .validate(&module)
        .map_err(|e| format!("{e:?}"))?;
    naga::back::wgsl::write_string(&module, &info, naga::back::wgsl::WriterFlags::empty())
        .map_err(|e| e.to_string())
}
