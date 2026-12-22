use phi_render::RenderPreference;

/// What a caller can change for one run of a project.
#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    /// The highest rendering level, in place of the level in the settings.
    pub level: Option<RenderPreference>,
}
