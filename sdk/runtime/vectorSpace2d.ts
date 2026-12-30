import { Vector2 } from '../math/Vector2';
import { physicsVector2 } from '../physics/PhysicsValidation';
import type { VectorSpace } from './QuerySpace';

/** The vector parts of the 2D wire that the queries and the character moves share. */
export const vectorSpace2d: VectorSpace<Vector2, [number, number]> = {
  dimension: '2d',
  checkVector: (value, field) => physicsVector2(value, field, 'finite'),
  numbersOf: ({ x, y }) => [x, y],
  vectorOf: (numbers) => new Vector2(...numbers),
};
