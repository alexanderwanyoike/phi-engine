import { Vector2 } from '../math/Vector2';
import type { ColliderShape2D } from '../physics/ColliderShape2D';
import { checkShape2D } from '../physics/ColliderShapeValidation';
import { physicsVector2 } from '../physics/PhysicsValidation';
import { writeShape2D } from './PhysicsWire';
import type { QuerySpace } from './QuerySpace';

export const querySpace2d: QuerySpace<Vector2, [number, number], ColliderShape2D> = {
  dimension: '2d',
  service: 'Physics2D',
  directionExample: '(1, 0)',
  checkVector: (value, field) => physicsVector2(value, field, 'finite'),
  checkShape: checkShape2D,
  numbersOf: ({ x, y }) => [x, y],
  vectorOf: (numbers) => new Vector2(...numbers),
  writeShape: writeShape2D,
};
