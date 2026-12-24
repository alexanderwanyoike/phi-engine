import { Vector3 } from '../math/Vector3';
import { physicsVector3 } from '../physics/PhysicsValidation';
import type { CharacterSpace } from './CharacterSpace';

export const characterSpace3d: CharacterSpace<Vector3, [number, number, number]> = {
  dimension: '3d',
  call: 'CharacterBody3D.moveAndSlide',
  checkVector: (value, field) => physicsVector3(value, field, 'finite'),
  numbersOf: (vector) => vector.toArray(),
  vectorOf: (numbers) => new Vector3(...numbers),
  zero: () => new Vector3(),
  transform: (entity) => entity.transform3d,
  rotation: (entity) => entity.transform3d.rotation.toArray(),
};
