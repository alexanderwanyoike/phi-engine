use serde::Deserialize;

/// How the renderer draws each particle of an emitter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ParticleDraw {
    #[default]
    Billboard,
    /// A quad with a length of `size + |velocity| * stretch` along the velocity.
    Velocity {
        #[serde(default = "one")]
        stretch: f32,
    },
    Flat,
    Ribbon,
}

fn one() -> f32 {
    1.0
}
