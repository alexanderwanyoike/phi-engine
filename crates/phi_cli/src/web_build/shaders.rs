use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

use phi_engine::{
    asset::AssetPath,
    render::RenderLevel,
    render_wgpu::game_shader::{compose_game_shader, ComposedShader, DepthPass, ShaderUse},
    scene::{GameMaterialLoader, GameShaderSource, MaterialShaderUse},
    ProjectSources,
};

use super::WebBuildError;

pub(super) fn compose(
    project: &ProjectSources,
    root: &Path,
) -> Result<BTreeMap<String, ComposedShader>, WebBuildError> {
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
    for (path, kind) in uses {
        let shader =
            GameShaderSource::from_bytes(&path, &project.read_asset(root, path.file().as_str())?)?;
        for (level, name) in [
            (RenderLevel::Full, "full"),
            (RenderLevel::Standard, "standard"),
        ] {
            let mut add = |usage: ShaderUse| -> Result<bool, WebBuildError> {
                let code = compose_game_shader(&shader, usage, level)?;
                let vertex = code.declares_vertex_hook();
                files.insert(
                    format!("composed/{path}.{}.{name}.wgsl", usage.name()),
                    code,
                );
                Ok(vertex)
            };
            if kind == MaterialShaderUse::Screen {
                add(ShaderUse::Screen)?;
                continue;
            }
            for skinned in [false, true] {
                if kind == MaterialShaderUse::Pass {
                    add(ShaderUse::Pass { skinned })?;
                } else if add(ShaderUse::Forward { skinned })? {
                    add(ShaderUse::Depth {
                        pass: DepthPass::Shadow,
                        skinned,
                    })?;
                    if level == RenderLevel::Full {
                        add(ShaderUse::Depth {
                            pass: DepthPass::AmbientOcclusion,
                            skinned,
                        })?;
                    }
                }
            }
        }
    }
    Ok(files)
}
