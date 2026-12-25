import { textureLinkFromWire, wireTextureLink, type TextureLinkWire } from '../render/TextureLink';
import { Color } from '../math/Color';
import { Sprite2D, type Sprite2DOptions } from '../scene/Sprite2D';
import { fromSpriteSnapshot } from './internal';

export type SpriteWire = Omit<Required<Sprite2DOptions>, 'color' | 'image'> & {
  color: [number, number, number, number];
  image: TextureLinkWire | null;
};

export function spriteToWire(sprite: Sprite2D): SpriteWire {
  return {
    color: sprite.color.toArray(),
    emissive: sprite.emissive,
    shape: sprite.shape,
    visible: sprite.visible,
    image: sprite.image === null ? null : wireTextureLink<'image'>(sprite.image),
    region: sprite.region,
    filter: sprite.filter,
    shapeHalfSize: sprite.shapeHalfSize,
  };
}

export function spriteFromWire(wire: SpriteWire): Sprite2D {
  return Sprite2D[fromSpriteSnapshot]({
    ...wire,
    color: new Color(...wire.color),
    image: wire.image === null ? null : textureLinkFromWire<'image'>(wire.image),
  });
}
