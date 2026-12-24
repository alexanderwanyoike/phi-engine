import { Vector3 } from '../math/Vector3';
import { physicsVector3 } from '../physics/PhysicsValidation';
import type { VectorSpace } from './QuerySpace';

/** The vector parts of the 3D wire that the queries and the character moves share. */
export const vectorSpace3d: VectorSpace<Vector3, [number, number, number]> = {
  dimension: '3d',
  checkVector: (value, field) => physicsVector3(value, field, 'finite'),
  numbersOf: (vector) => vector.toArray(),
  vectorOf: (numbers) => new Vector3(...numbers),
};
