import { Vector2 } from '../math/Vector2';
import { physicsVector2 } from '../physics/PhysicsValidation';
import type { CharacterSpace } from './CharacterSpace';

export const characterSpace2d: CharacterSpace<Vector2, [number, number]> = {
  dimension: '2d',
  call: 'CharacterBody2D.moveAndSlide',
  checkVector: (value, field) => physicsVector2(value, field, 'finite'),
  numbersOf: ({ x, y }) => [x, y],
  vectorOf: (numbers) => new Vector2(...numbers),
  zero: () => new Vector2(),
  transform: (entity) => entity.transform2d,
  rotation: (entity) => entity.transform2d.rotation,
};
