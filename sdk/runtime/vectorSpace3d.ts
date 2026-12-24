import { Vector3 } from '../math/Vector3';
import { physicsVector3 } from '../physics/PhysicsValidation';
import type { QuerySpace } from './QuerySpace';

/** The vector parts of the 3D wire that the queries and the character moves share. */
export const vectorSpace3d: Pick<
  QuerySpace<Vector3, [number, number, number], never>,
  'dimension' | 'checkVector' | 'numbersOf' | 'vectorOf'
> = {
  dimension: '3d',
  checkVector: (value, field) => physicsVector3(value, field, 'finite'),
  numbersOf: (vector) => vector.toArray(),
  vectorOf: (numbers) => new Vector3(...numbers),
};
