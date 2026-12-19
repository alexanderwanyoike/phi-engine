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
    web_shader, ProjectSources,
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
    let mut indices = BTreeMap::new();
    for (path, kind) in uses {
        // The browser draws the built-in gradient sky, so a sky shader has no web variant.
        if kind == MaterialShaderUse::Sky {
            continue;
        }
        let shader =
            GameShaderSource::from_bytes(&path, &project.read_asset(root, path.file().as_str())?)?;
        let file = path.file().as_str();
        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let mut add = |usage: ShaderUse, code: ComposedShader| -> Result<(), WebBuildError> {
                files.insert(
                    web_shader::source_path(file, usage.name(), level),
                    code.wgsl().to_owned(),
                );
                indices
                    .entry(web_shader::index_path(file, level))
                    .or_insert_with(BTreeMap::new)
                    .insert(
                        usage.name(),
                        serde_json::to_value(code.symbols()).map_err(WebBuildError::ShaderIndex)?,
                    );
                Ok(())
            };
            let usage = |skinned| match kind {
                MaterialShaderUse::Screen => ShaderUse::Screen,
                MaterialShaderUse::Pass => ShaderUse::Pass { skinned },
                MaterialShaderUse::Mesh => ShaderUse::Forward { skinned },
                MaterialShaderUse::Sky => unreachable!("the loop skips sky shaders"),
            };
            let code = compose_game_shader(&shader, usage(false), level)?;
            if kind == MaterialShaderUse::Screen {
                add(ShaderUse::Screen, code)?;
                continue;
            }
            let depth = kind == MaterialShaderUse::Mesh && code.declares_vertex_hook();
            let parameters = code.material_layout().clone();
            add(usage(false), code)?;
            let mut variant =
                |usage| add(usage, shader_variant(&shader, usage, level, &parameters)?);
            variant(usage(true))?;
            if depth {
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
    for (path, metadata) in indices {
        files.insert(
            path,
            serde_json::to_string(&metadata).map_err(WebBuildError::ShaderIndex)?,
        );
    }
    Ok(files)
}
