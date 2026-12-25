use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use phi_core::Entity;
use phi_render::{draw_order_2d, FrameDesc, SpriteDesc};
use phi_scene::{ImageFilter, LayerMask, TextureLink};

use crate::particle_batch::ParticleBatch;

pub(crate) const MAX_SPRITES: usize = 16_384;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct SpriteInstance {
    pos_rot_z: [f32; 4],
    scale_shape_em: [f32; 4],
    color: [f32; 4],
    uv_rect: [f32; 4],
}

impl SpriteInstance {
    pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
        0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4
    ];

    fn new(sprite: &SpriteDesc, uv_rect: [f32; 4]) -> Self {
        let tr = &sprite.transform;
        let scale = sprite.quad_scale();
        Self {
            pos_rot_z: [tr.position.x, tr.position.y, tr.rotation, tr.z],
            scale_shape_em: [
                scale.x,
                scale.y,
                sprite.shape.as_u32() as f32,
                sprite.emissive,
            ],
            color: sprite.color.to_array(),
            uv_rect,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpriteKind {
    Shape,
    Image(TextureLink, ImageFilter),
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SpriteRun {
    pub(crate) kind: SpriteKind,
    pub(crate) instances: Range<u32>,
}

/// One step of the 2D draw order.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum SpriteItem {
    Sprites(SpriteRun),
    /// The index of a draw in the 2D particle batch of the view.
    Particles(usize),
}

pub(crate) struct SpriteBatch {
    pub(crate) instances: Vec<SpriteInstance>,
    pub(crate) items: Vec<SpriteItem>,
}

impl SpriteBatch {
    pub(crate) fn new(
        frame: &FrameDesc,
        mask: LayerMask,
        mut include: impl FnMut(usize, &SpriteDesc) -> bool,
        particles: &ParticleBatch,
    ) -> Self {
        let mut batch = Self {
            instances: Vec::with_capacity(frame.sprites.len().min(MAX_SPRITES)),
            items: Vec::new(),
        };
        let mut next_particles = 0;
        for (_, sprite) in frame
            .sprites
            .iter()
            .enumerate()
            .filter(|(_, sprite)| mask.includes(sprite.layer_bit))
            .filter(|(index, sprite)| include(*index, sprite))
            .take(MAX_SPRITES)
        {
            let (kind, uv_rect) = match sprite.image {
                None => (SpriteKind::Shape, [0.0, 0.0, 1.0, 1.0]),
                Some(TextureLink::Image(handle)) => {
                    let Some(image) = frame.assets.images.get(handle) else {
                        continue;
                    };
                    let Some(region) = sprite.pixel_region(image) else {
                        continue;
                    };
                    let w = image.width() as f32;
                    let h = image.height() as f32;
                    let uv = [
                        region.x as f32 / w,
                        region.y as f32 / h,
                        (region.x + region.width) as f32 / w,
                        (region.y + region.height) as f32 / h,
                    ];
                    (
                        SpriteKind::Image(TextureLink::Image(handle), sprite.filter),
                        uv,
                    )
                }
                Some(link @ TextureLink::Render(_)) if sprite.region.is_none() => {
                    (SpriteKind::Image(link, sprite.filter), [0.0, 0.0, 1.0, 1.0])
                }
                Some(TextureLink::Render(_)) => continue,
            };
            if let Some(entity) = sprite.entity {
                next_particles =
                    batch.push_particles(particles, next_particles, (sprite.transform.z, entity));
            }
            let index = batch.instances.len() as u32;
            batch.instances.push(SpriteInstance::new(sprite, uv_rect));
            match batch.items.last_mut() {
                Some(SpriteItem::Sprites(run)) if run.kind == kind => run.instances.end += 1,
                _ => batch.items.push(SpriteItem::Sprites(SpriteRun {
                    kind,
                    instances: index..index + 1,
                })),
            }
        }
        batch
            .items
            .extend((next_particles..particles.draws.len()).map(SpriteItem::Particles));
        batch
    }

    /// Adds the particle draws from `next` that go before a sprite with the given key, and
    /// gives the index of the next draw.
    fn push_particles(
        &mut self,
        particles: &ParticleBatch,
        next: usize,
        sprite: (f32, Entity),
    ) -> usize {
        let count = particles.draws[next..]
            .iter()
            .take_while(|draw| draw_order_2d((draw.depth, draw.entity), sprite).is_lt())
            .count();
        self.items
            .extend((next..next + count).map(SpriteItem::Particles));
        next + count
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub(crate) fn runs(&self) -> impl Iterator<Item = &SpriteRun> {
        self.items.iter().filter_map(|item| match item {
            SpriteItem::Sprites(run) => Some(run),
            SpriteItem::Particles(_) => None,
        })
    }
}
