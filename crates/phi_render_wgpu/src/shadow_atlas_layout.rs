use phi_render::{RenderLevel, ShadowAtlasSize};

#[derive(Debug, Clone, Copy)]
pub(crate) struct ShadowSlot {
    pub(crate) origin: [u32; 2],
    pub(crate) side: u32,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ShadowAtlasLayout {
    side: u32,
    sun_slots: u32,
}

impl ShadowAtlasLayout {
    // The shared atlas follows the Godot 4.5.1 compatibility renderer (MIT). See THIRD_PARTY.md.
    pub(crate) fn new(level: RenderLevel, request: ShadowAtlasSize, limit: u32) -> Self {
        let (default_side, sun_slots) = match level {
            RenderLevel::Full => (4096, 4),
            RenderLevel::Standard => (2048, 2),
            RenderLevel::Basic => (1, 0),
        };
        let side = match u32::from(request) {
            0 => default_side,
            requested => requested,
        };
        Self {
            side: side.min(limit),
            sun_slots,
        }
    }

    pub(crate) fn side(self) -> u32 {
        self.side
    }

    pub(crate) fn sun_slot_count(self) -> usize {
        self.sun_slots as usize
    }

    pub(crate) fn sun_slot(self, index: u32) -> Option<ShadowSlot> {
        if index >= self.sun_slots {
            return None;
        }
        let side = self.side / self.sun_slots;
        Some(ShadowSlot {
            origin: [index * side, 0],
            side,
        })
    }
}
