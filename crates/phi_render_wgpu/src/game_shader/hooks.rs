use std::borrow::Cow;

#[derive(Clone, Copy)]
pub(super) enum GameHook {
    Vertex,
    Surface,
    Light,
}

impl GameHook {
    pub(super) fn named(name: &str) -> Option<Self> {
        match name {
            "vertex" => Some(Self::Vertex),
            "surface" => Some(Self::Surface),
            "light" => Some(Self::Light),
            _ => None,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Vertex => "vertex",
            Self::Surface => "surface",
            Self::Light => "light",
        }
    }

    pub(super) fn signature(self) -> &'static str {
        match self {
            Self::Vertex => "fn vertex(in: Vertex) -> Vertex",
            Self::Surface => "fn surface(in: SurfaceInput) -> Surface",
            Self::Light => "fn light(in: LightInput) -> LightOutput",
        }
    }
}

#[derive(Default)]
pub(super) struct GameHooks {
    vertex: Option<String>,
    surface: bool,
    light: bool,
}

impl GameHooks {
    pub(super) fn is_empty(&self) -> bool {
        self.vertex.is_none() && !self.surface && !self.light
    }

    pub(super) fn enable(&mut self, hook: GameHook) {
        match hook {
            GameHook::Vertex => self.vertex = Some("material::vertex".to_owned()),
            GameHook::Surface => self.surface = true,
            GameHook::Light => self.light = true,
        }
    }

    pub(super) fn link_default_vertex(&mut self, game: &mut String) {
        let mut name = String::from("phi_default_vertex");
        while game.contains(&name) {
            name.push('0');
        }
        game.push_str(&format!(
            "\nfn {name}(v: phi::material::hooks::Vertex) -> phi::material::hooks::Vertex {{ return phi::material::hooks::default_vertex(v); }}"
        ));
        self.vertex = Some(format!("material::{name}"));
    }

    pub(super) fn shim(&self) -> Cow<'static, str> {
        if self.is_empty() {
            return Cow::Borrowed(include_str!("../shaders/material/builtin_hooks.wesl"));
        }
        let vertex = self.vertex.as_deref().unwrap_or("default_vertex");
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

fn hook_vertex(v: Vertex) -> Vertex {{ return {vertex}(v); }}
fn hook_surface(s: SurfaceInput) -> Surface {{ return {surface}(s); }}
fn hook_light(l: LightInput) -> LightOutput {{ return {light}(l); }}
"#,
        ))
    }
}

/// Links `hook_sky` of the sky template to the `sky` function of the game.
pub(super) const SKY_SHIM: (&[&str], &str) = (
    &["material", "sky_hook"],
    r#"
import game::material;
import super::super::sky::SkyInput;

fn hook_sky(input: SkyInput) -> vec3<f32> { return material::sky(input); }
"#,
);
