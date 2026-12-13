use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use phi_engine::{
    asset::AssetPath,
    render::RenderLevel,
    render_wgpu::game_shader::{
        compose_game_shader, shader_variant, ComposedShader, DepthPass, ShaderUse,
    },
    scene::{GameMaterialLoader, GameShaderSource, MaterialShaderUse},
    ProjectSources,
};

use super::WebBuildError;

pub(super) fn compose(
    project: &ProjectSources,
    root: &Path,
) -> Result<BTreeMap<String, String>, WebBuildError> {
    let mut uses = BTreeSet::new();
    for file in &project.assets {
        if Path::new(file)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("mat"))
        {
            uses.extend(GameMaterialLoader::shaders(
                &project.read_asset(root, file)?,
                &AssetPath::new(file)?,
            )?);
        }
    }
    let mut files = BTreeMap::new();
    let mut layouts = BTreeMap::new();
    for (path, kind) in uses {
        let shader =
            GameShaderSource::from_bytes(&path, &project.read_asset(root, path.file().as_str())?)?;
        for (level, name) in [
            (RenderLevel::Full, "full"),
            (RenderLevel::Standard, "standard"),
        ] {
            let mut add = |usage: ShaderUse, code: ComposedShader| -> Result<(), WebBuildError> {
                files.insert(
                    format!("composed/{path}.{}.{name}.wgsl", usage.name()),
                    code.wgsl().to_owned(),
                );
                layouts
                    .entry(format!("composed/{path}.{name}.json"))
                    .or_insert_with(BTreeMap::new)
                    .insert(
                        usage.name(),
                        serde_json::to_value(code).map_err(WebBuildError::ShaderLayout)?,
                    );
                Ok(())
            };
            let rigid = match kind {
                MaterialShaderUse::Screen => ShaderUse::Screen,
                MaterialShaderUse::Pass => ShaderUse::Pass { skinned: false },
                MaterialShaderUse::Mesh => ShaderUse::Forward { skinned: false },
            };
            let code = compose_game_shader(&shader, rigid, level)?;
            let vertex = code.declares_vertex_hook();
            let parameters = code.material_layout().clone();
            add(rigid, code)?;
            let mut variant =
                |usage| add(usage, shader_variant(&shader, usage, level, &parameters)?);
            match kind {
                MaterialShaderUse::Screen => continue,
                MaterialShaderUse::Pass => variant(ShaderUse::Pass { skinned: true })?,
                MaterialShaderUse::Mesh => {
                    variant(ShaderUse::Forward { skinned: true })?;
                    if vertex {
                        for skinned in [false, true] {
                            variant(ShaderUse::Depth {
                                pass: DepthPass::Shadow,
                                skinned,
                            })?;
                            if level == RenderLevel::Full {
                                variant(ShaderUse::Depth {
                                    pass: DepthPass::AmbientOcclusion,
                                    skinned,
                                })?;
                            }
                        }
                    }
                }
            }
        }
    }
    for (path, metadata) in layouts {
        files.insert(
            path,
            serde_json::to_string(&metadata).map_err(WebBuildError::ShaderLayout)?,
        );
    }
    Ok(files)
}
