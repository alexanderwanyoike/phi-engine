import { Vector2 } from '../math/Vector2';
import type { ColliderShape2D } from '../physics/ColliderShape2D';
import { checkShape2D } from '../physics/ColliderShapeValidation';
import { writeShape2D } from './PhysicsWire';
import type { QuerySpace } from './QuerySpace';
import { vectorSpace2d } from './vectorSpace2d';

export const querySpace2d: QuerySpace<Vector2, [number, number], ColliderShape2D> = {
  ...vectorSpace2d,
  service: 'Physics2D',
  directionExample: '(1, 0)',
  checkShape: checkShape2D,
  writeShape: writeShape2D,
};
