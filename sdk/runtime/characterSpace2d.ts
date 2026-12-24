import { Vector2 } from '../math/Vector2';
import type { CharacterSpace } from './CharacterSpace';
import { vectorSpace2d } from './vectorSpace2d';

export const characterSpace2d: CharacterSpace<Vector2, [number, number]> = {
  ...vectorSpace2d,
  call: 'CharacterBody2D.moveAndSlide',
  zero: () => new Vector2(),
  transform: (entity) => entity.transform2d,
  rotation: (entity) => entity.transform2d.rotation,
};
