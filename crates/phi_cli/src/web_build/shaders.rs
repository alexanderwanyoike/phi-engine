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
        let usage: fn(bool) -> ShaderUse = match kind {
            MaterialShaderUse::Screen => |_| ShaderUse::Screen,
            MaterialShaderUse::Pass => |skinned| ShaderUse::Pass { skinned },
            MaterialShaderUse::Mesh => |skinned| ShaderUse::Forward { skinned },
            // Sky shaders have no web variant yet. An empty index lets the sky material load.
            MaterialShaderUse::Sky => {
                for level in [RenderLevel::Full, RenderLevel::Standard] {
                    indices
                        .entry(web_shader::index_path(path.file().as_str(), level))
                        .or_insert_with(BTreeMap::new);
                }
                continue;
            }
        };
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

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_sky_shader_gets_the_sky_variant_for_each_level() {
        let root =
            std::env::temp_dir().join(format!("phi-sky-shader-index-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("scenes")).unwrap();
        fs::create_dir_all(root.join("assets/materials")).unwrap();
        fs::create_dir_all(root.join("assets/shaders")).unwrap();
        fs::write(
            root.join("phi.toml"),
            "[project]\nname = \"sky\"\nentry_scene = \"scenes/main.scn\"\n",
        )
        .unwrap();
        fs::write(root.join("scenes/main.scn"), r#"{"version": 21}"#).unwrap();
        fs::write(
            root.join("assets/materials/sky.mat"),
            r#"{"kind": "sky", "shader": "assets/shaders/sky.wesl"}"#,
        )
        .unwrap();
        fs::write(
            root.join("assets/shaders/sky.wesl"),
            "import phi::sky::SkyInput; fn sky(input: SkyInput) -> vec3<f32> { return input.ray; }",
        )
        .unwrap();
        let project = ProjectSources::read(&root).unwrap();

        let files = compose(&project, &root).unwrap();

        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let index = web_shader::index_path("assets/shaders/sky.wesl", level);
            let index: serde_json::Value = serde_json::from_str(&files[&index]).unwrap();
            assert!(index.get("sky").is_some(), "{level:?}: {index}");
            let source = web_shader::source_path("assets/shaders/sky.wesl", "sky", level);
            assert!(
                files
                    .get(&source)
                    .is_some_and(|wgsl| wgsl.contains("fs_sky")),
                "{source}"
            );
        }
        fs::remove_dir_all(&root).unwrap();
    }
}
