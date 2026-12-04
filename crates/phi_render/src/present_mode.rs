/// The present mode of the window surface for the vsync setting of the player.
pub(crate) fn present_mode(vsync: bool) -> wgpu::PresentMode {
    if vsync {
        wgpu::PresentMode::AutoVsync
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}

#[cfg(test)]
mod tests {
    use super::present_mode;

    #[test]
    fn vsync_on_waits_for_the_display() {
        assert_eq!(present_mode(true), wgpu::PresentMode::AutoVsync);
    }

    #[test]
    fn vsync_off_uses_a_mode_that_does_not_wait_where_the_backend_has_one() {
        // wgpu uses Immediate or Mailbox for AutoNoVsync, and Fifo only when the surface has neither.
        assert_eq!(present_mode(false), wgpu::PresentMode::AutoNoVsync);
    }
}
