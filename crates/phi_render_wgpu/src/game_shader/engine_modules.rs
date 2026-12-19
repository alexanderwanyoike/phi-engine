use std::borrow::Cow;

use phi_scene::GameShaderSource;
use wesl::{
    error::ResolveError,
    resolver::{Resolver, VirtualResolver},
    syntax::{ModulePath, PathOrigin},
};

const MODULES: &[(&[&str], &str)] = &[
    (
        &["material", "depth"],
        include_str!("../shaders/material/depth.wesl"),
    ),
    (
        &["material", "forward"],
        include_str!("../shaders/material/forward.wesl"),
    ),
    (
        &["material", "hooks"],
        include_str!("../shaders/material/hooks.wesl"),
    ),
    (
        &["material", "mesh"],
        include_str!("../shaders/material/mesh.wesl"),
    ),
    (
        &["material", "surface"],
        include_str!("../shaders/material/surface.wesl"),
    ),
    (
        &["material", "vertex"],
        include_str!("../shaders/material/vertex.wesl"),
    ),
    (
        &["mesh_vertex"],
        include_str!("../shaders/mesh_vertex.wesl"),
    ),
    (
        &["scene_color"],
        include_str!("../shaders/scene_color.wesl"),
    ),
    (&["tonemap"], include_str!("../shaders/tonemap.wesl")),
    (
        &["color_grading"],
        include_str!("../shaders/color_grading.wesl"),
    ),
    (
        &["ibl_sampling"],
        include_str!("../shaders/ibl_sampling.wesl"),
    ),
    (
        &["shadow_sampling"],
        include_str!("../shaders/shadow_sampling.wesl"),
    ),
    (
        &["shadow_uniform"],
        include_str!("../shaders/shadow_uniform.wesl"),
    ),
    (&["screen"], include_str!("../shaders/screen.wesl")),
    (
        &["material", "screen"],
        include_str!("../shaders/material/screen.wesl"),
    ),
    (&["view"], include_str!("../shaders/view.wesl")),
    (&["sky"], include_str!("../shaders/sky.wesl")),
    (
        &["material", "sky"],
        include_str!("../shaders/material/sky.wesl"),
    ),
];

pub(super) fn module_path(package: &str, components: &[&str]) -> ModulePath {
    ModulePath {
        origin: PathOrigin::Package(package.to_owned()),
        components: components.iter().map(|part| (*part).to_owned()).collect(),
    }
}

pub(super) struct ShaderResolver {
    modules: VirtualResolver<'static>,
    game_filename: String,
}

impl ShaderResolver {
    /// `shim` is the module at `shim_path` that links the hooks of the template to the game.
    pub(super) fn new(
        shader: &GameShaderSource,
        game: String,
        (shim_path, shim): (&[&str], Cow<'static, str>),
    ) -> Self {
        let mut modules = VirtualResolver::new();
        for (components, source) in MODULES {
            modules.add_module(module_path("phi", components), Cow::Borrowed(source));
        }
        modules.add_module(module_path("game", &["material"]), Cow::Owned(game));
        modules.add_module(module_path("phi", shim_path), shim);
        Self {
            modules,
            game_filename: shader.path().to_string(),
        }
    }
}

impl Resolver for ShaderResolver {
    fn resolve_source<'a>(&'a self, path: &ModulePath) -> Result<Cow<'a, str>, ResolveError> {
        self.modules.resolve_source(&self.canonical_path(path))
    }

    fn display_name(&self, path: &ModulePath) -> Option<String> {
        (self.canonical_path(path) == module_path("game", &["material"]))
            .then(|| self.game_filename.clone())
    }

    fn canonical_path(&self, path: &ModulePath) -> ModulePath {
        // The shim imports the game, and the game imports Phi's hook types.
        // Both imports must resolve to one virtual module, not a second copy of its types.
        let package = match &path.origin {
            PathOrigin::Package(name) if name == "phi/game" => "game",
            PathOrigin::Package(name) if name == "game/phi" => "phi",
            _ => return path.clone(),
        };
        ModulePath {
            origin: PathOrigin::Package(package.to_owned()),
            components: path.components.clone(),
        }
    }
}
