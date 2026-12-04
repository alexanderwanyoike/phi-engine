use phi_render::{choose_level, Platform, Probe, RenderLevel};

#[test]
fn chooses_the_best_available_level() {
    for (platform, full, standard, full_opt_in, expected) in [
        (Platform::Desktop, true, true, false, RenderLevel::Full),
        (Platform::Desktop, false, true, false, RenderLevel::Standard),
        (Platform::Desktop, false, false, false, RenderLevel::Basic),
        (Platform::Browser, true, true, false, RenderLevel::Full),
        (Platform::Browser, false, true, false, RenderLevel::Standard),
        (Platform::Browser, false, false, false, RenderLevel::Basic),
        (
            Platform::LinuxBrowser,
            true,
            true,
            false,
            RenderLevel::Standard,
        ),
        (Platform::LinuxBrowser, true, true, true, RenderLevel::Full),
        (
            Platform::LinuxBrowser,
            true,
            false,
            false,
            RenderLevel::Basic,
        ),
    ] {
        assert_eq!(
            choose_level(&Probe {
                platform,
                full,
                standard,
                full_opt_in,
                forced: None
            }),
            expected
        );
    }
}

#[test]
fn a_forced_level_is_a_ceiling_not_a_requirement() {
    for (full, standard, forced, expected) in [
        (true, true, RenderLevel::Standard, RenderLevel::Standard),
        (true, true, RenderLevel::Basic, RenderLevel::Basic),
        (false, true, RenderLevel::Full, RenderLevel::Standard),
        (true, false, RenderLevel::Standard, RenderLevel::Basic),
        (false, false, RenderLevel::Full, RenderLevel::Basic),
    ] {
        assert_eq!(
            choose_level(&Probe {
                platform: Platform::Desktop,
                full,
                standard,
                full_opt_in: false,
                forced: Some(forced)
            }),
            expected
        );
    }
}
