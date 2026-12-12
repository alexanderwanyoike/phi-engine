use std::borrow::Cow;

#[derive(Clone, Copy)]
pub(super) enum GameHook {
    Surface,
    Light,
}

impl GameHook {
    pub(super) fn named(name: &str) -> Option<Self> {
        match name {
            "surface" => Some(Self::Surface),
            "light" => Some(Self::Light),
            _ => None,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Surface => "surface",
            Self::Light => "light",
        }
    }

    pub(super) fn signature(self) -> &'static str {
        match self {
            Self::Surface => "fn surface(in: SurfaceInput) -> Surface",
            Self::Light => "fn light(in: LightInput) -> LightOutput",
        }
    }
}

#[derive(Default)]
pub(super) struct GameHooks {
    surface: bool,
    light: bool,
}

impl GameHooks {
    pub(super) fn is_empty(&self) -> bool {
        !self.surface && !self.light
    }

    pub(super) fn enable(&mut self, hook: GameHook) {
        match hook {
            GameHook::Surface => self.surface = true,
            GameHook::Light => self.light = true,
        }
    }

    pub(super) fn shim(&self) -> Cow<'static, str> {
        if self.is_empty() {
            return Cow::Borrowed(include_str!("../shaders/material/builtin_hooks.wesl"));
        }
        let surface = if self.surface {
            "material::surface"
        } else {
            "default_surface"
        };
        // Godot 4.4 keeps the light loop in the engine and lets a game provide one light function.
        // See THIRD_PARTY.md.
        let light = if self.light {
            "material::light"
        } else {
            "default_light"
        };
        Cow::Owned(format!(
            r#"
import game::material;
import super::hooks::{{Vertex, Surface, SurfaceInput, LightInput, LightOutput, default_vertex, default_surface, default_light}};

fn hook_vertex(v: Vertex) -> Vertex {{ return default_vertex(v); }}
fn hook_surface(s: SurfaceInput) -> Surface {{ return {surface}(s); }}
fn hook_light(l: LightInput) -> LightOutput {{ return {light}(l); }}
"#,
        ))
    }
}
