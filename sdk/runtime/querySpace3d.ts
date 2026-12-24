import { Vector3 } from '../math/Vector3';
import type { ColliderShape3D } from '../physics/ColliderShape3D';
import { checkShape3D } from '../physics/ColliderShapeValidation';
import { physicsVector3 } from '../physics/PhysicsValidation';
import { writeShape3D } from './PhysicsWire';
import type { QuerySpace } from './QuerySpace';

export const querySpace3d: QuerySpace<Vector3, [number, number, number], ColliderShape3D> = {
  dimension: '3d',
  service: 'Physics',
  directionExample: '(1, 0, 0)',
  checkVector: (value, field) => physicsVector3(value, field, 'finite'),
  checkShape: checkShape3D,
  numbersOf: (vector) => vector.toArray(),
  vectorOf: (numbers) => new Vector3(...numbers),
  writeShape: writeShape3D,
};
