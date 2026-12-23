use phi_engine::{HostError, ProjectError};

use crate::error_kind::ErrorKind;

/// An error that stops a game in a page, with the text for the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GameError {
    pub(crate) kind: ErrorKind,
    pub(crate) message: String,
}

impl GameError {
    pub(crate) fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub(crate) fn missing_file(path: &str) -> Self {
        Self::new(
            ErrorKind::MissingFile,
            format!("the game has no file {path}"),
        )
    }
}

impl From<ProjectError> for GameError {
    fn from(error: ProjectError) -> Self {
        let kind = match error {
            ProjectError::MissingScene(_)
            | ProjectError::MissingFont(_)
            | ProjectError::MissingPrefab { .. }
            | ProjectError::MissingAsset { .. } => ErrorKind::MissingFile,
            _ => ErrorKind::Engine,
        };
        Self::new(kind, error.to_string())
    }
}

impl From<HostError> for GameError {
    fn from(error: HostError) -> Self {
        let kind = match error {
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            // Another level cannot fix a validation error or the size of a texture in phi.toml.
            HostError::Graphics(
                phi_engine::render::RenderError::GpuValidation(_)
                | phi_engine::render::RenderError::RenderTextureSize { .. },
            ) => ErrorKind::Engine,
            #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
            HostError::Graphics(_) => ErrorKind::NoGraphics,
            #[cfg(all(target_arch = "wasm32", feature = "basic"))]
            HostError::CpuGraphics(_) => ErrorKind::NoGraphics,
            #[cfg(not(target_arch = "wasm32"))]
            HostError::CpuGraphics(_) => ErrorKind::Engine,
            HostError::Script(_) => ErrorKind::Script,
            HostError::EventLoop(_) => ErrorKind::Engine,
            #[cfg(target_arch = "wasm32")]
            HostError::Page(_) => ErrorKind::Engine,
        };
        Self::new(kind, error.to_string())
    }
}

#[cfg(target_arch = "wasm32")]
impl From<GameError> for wasm_bindgen::JsValue {
    /// A JavaScript `Error` with the message, and the kind in its `kind` property.
    fn from(error: GameError) -> Self {
        let value = js_sys::Error::new(&error.message);
        js_sys::Reflect::set(&value, &"kind".into(), &error.kind.name().into())
            .expect("Reflect.set fails only on a frozen object, and a new Error is not frozen");
        value.into()
    }
}

#[cfg(test)]
mod tests {
    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    use phi_engine::render::RenderError;
    #[cfg(all(target_arch = "wasm32", feature = "basic"))]
    use phi_engine::render_cpu::CpuRenderError;

    use super::*;

    #[test]
    fn a_missing_scene_is_a_missing_file_with_its_path() {
        let error = GameError::from(ProjectError::MissingScene("scenes/main.scn".to_owned()));

        assert_eq!(error.kind, ErrorKind::MissingFile);
        assert!(error.message.contains("scenes/main.scn"), "{error:?}");
    }

    #[test]
    fn a_missing_prefab_is_a_missing_file_with_its_path() {
        let error = GameError::from(ProjectError::MissingPrefab {
            scene: "scenes/main.scn".into(),
            prefab: "prefabs/room.pfb".into(),
        });
        assert_eq!(error.kind, ErrorKind::MissingFile);
        assert!(error.message.contains("prefabs/room.pfb"));
    }

    #[test]
    fn a_missing_font_is_a_missing_file_with_its_path() {
        let error = GameError::from(ProjectError::MissingFont("fonts/Extra.ttf".to_owned()));

        assert_eq!(error.kind, ErrorKind::MissingFile);
        assert!(error.message.contains("fonts/Extra.ttf"), "{error:?}");
    }

    #[test]
    fn a_missing_asset_is_a_missing_file_with_its_scene_and_path() {
        let error = GameError::from(ProjectError::MissingAsset {
            scene: "scenes/main.scn".into(),
            path: "assets/images/player.png".into(),
        });
        assert_eq!(error.kind, ErrorKind::MissingFile);
        assert!(error.message.contains("scenes/main.scn"), "{error:?}");
        assert!(
            error.message.contains("assets/images/player.png"),
            "{error:?}"
        );
    }

    #[test]
    fn a_missing_manifest_is_a_missing_file() {
        let error = GameError::missing_file("phi.toml");

        assert_eq!(error.kind, ErrorKind::MissingFile);
        assert!(error.message.contains("phi.toml"), "{error:?}");
    }

    #[test]
    fn a_script_error_keeps_the_message_of_the_script() {
        let error = GameError::from(HostError::Script("Error: the lamp broke".to_owned()));

        assert_eq!(error.kind, ErrorKind::Script);
        assert!(error.message.contains("Error: the lamp broke"), "{error:?}");
    }

    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    #[test]
    fn no_graphics_adapter_is_no_graphics() {
        let error = GameError::from(HostError::Graphics(RenderError::NoAdapter));

        assert_eq!(error.kind, ErrorKind::NoGraphics);
    }

    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    #[test]
    fn a_shader_validation_error_is_an_engine_error() {
        let error = GameError::from(HostError::Graphics(RenderError::GpuValidation(
            "invalid shader".to_owned(),
        )));

        assert_eq!(error.kind, ErrorKind::Engine);
    }

    #[cfg(not(all(target_arch = "wasm32", feature = "basic")))]
    #[test]
    fn a_render_texture_above_the_limit_is_an_engine_error_with_its_name_and_the_limit() {
        let error = GameError::from(HostError::Graphics(RenderError::RenderTextureSize {
            name: "feed".to_owned(),
            width: 32768,
            height: 32768,
            max: 8192,
        }));

        assert_eq!(error.kind, ErrorKind::Engine);
        assert!(error.message.contains("\"feed\""), "{error:?}");
        assert!(error.message.contains("32768 by 32768"), "{error:?}");
        assert!(error.message.contains("8192"), "{error:?}");
    }

    #[cfg(all(target_arch = "wasm32", feature = "basic"))]
    #[test]
    fn no_canvas_context_is_no_graphics() {
        let problem = "the 2D canvas context is unavailable";
        let error = GameError::from(HostError::CpuGraphics(CpuRenderError::Present(
            problem.to_owned(),
        )));

        assert_eq!(error.kind, ErrorKind::NoGraphics);
        assert!(error.message.contains(problem));
    }
}
