import { Color } from '../math/Color';
import { Sprite2D, type Sprite2DOptions } from '../scene/Sprite2D';
import { fromSpriteSnapshot, rawColor } from './internal';

export type SpriteWire = Omit<Required<Sprite2DOptions>, 'color' | 'image'> & {
  color: [number, number, number, number];
  image: string | null;
};

export function spriteToWire(sprite: Sprite2D): SpriteWire {
  return {
    color: sprite[rawColor].toArray(),
    emissive: sprite.emissive,
    shape: sprite.shape,
    visible: sprite.visible,
    image: sprite.image,
    region: sprite.region,
    filter: sprite.filter,
  };
}

export function spriteFromWire(wire: SpriteWire): Sprite2D {
  return Sprite2D[fromSpriteSnapshot]({
    ...wire,
    color: new Color(...wire.color),
    image: wire.image as Sprite2D['image'],
  });
}
