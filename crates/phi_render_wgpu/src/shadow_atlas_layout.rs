use phi_render::{RenderLevel, ShadowAtlasSize, ShadowedLightLimit};

pub(crate) const POINT_FACE_COUNT: usize = 6;

#[derive(Debug, Clone, Copy)]
pub(crate) struct ShadowSlot {
    pub(crate) origin: [u32; 2],
    pub(crate) side: u32,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct ShadowAtlasLayout {
    side: u32,
    sun_slots: u32,
    local_limit: u32,
    local_columns: u32,
}

impl ShadowAtlasLayout {
    // The shared atlas follows the Godot 4.5.1 compatibility renderer (MIT). See THIRD_PARTY.md.
    pub(crate) fn new(level: RenderLevel, request: ShadowAtlasSize, limit: u32) -> Self {
        let (default_side, sun_slots, local_columns) = match level {
            RenderLevel::Full => (4096, 4, 10),
            RenderLevel::Standard => (2048, 2, 8),
            RenderLevel::Basic => (1, 0, 0),
        };
        let side = match u32::from(request) {
            0 => default_side,
            requested => requested,
        };
        Self {
            side: side.min(limit),
            sun_slots,
            local_limit: local_light_limit(level),
            local_columns,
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
    pub(crate) fn point_slot(self, light: u32, face: u32) -> Option<ShadowSlot> {
        if light >= self.local_limit || face >= POINT_FACE_COUNT as u32 {
            return None;
        }
        self.local_slot(light * POINT_FACE_COUNT as u32 + face)
    }

    pub(crate) fn spot_slot(self, light: u32) -> Option<ShadowSlot> {
        if light >= self.local_limit {
            return None;
        }
        self.local_slot(self.local_limit * POINT_FACE_COUNT as u32 + light)
    }

    fn local_slot(self, index: u32) -> Option<ShadowSlot> {
        let top = self.side / self.sun_slots;
        let side = self.side / self.local_columns;
        (side > 0).then_some(ShadowSlot {
            origin: [
                (index % self.local_columns) * side,
                top + (index / self.local_columns) * side,
            ],
            side,
        })
    }
}

pub(crate) fn local_light_limit(level: RenderLevel) -> u32 {
    match level {
        RenderLevel::Full => ShadowedLightLimit::MAX,
        RenderLevel::Standard => 4,
        RenderLevel::Basic => 0,
    }
}
