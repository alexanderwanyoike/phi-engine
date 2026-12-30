import { Vector3 } from '../math/Vector3';
import type { ColliderShape3D } from '../physics/ColliderShape3D';
import { checkShape3D } from '../physics/ColliderShapeValidation';
import { writeShape3D } from './PhysicsWire';
import type { QuerySpace } from './QuerySpace';
import { vectorSpace3d } from './vectorSpace3d';

export const querySpace3d: QuerySpace<Vector3, [number, number, number], ColliderShape3D> = {
  ...vectorSpace3d,
  service: 'Physics',
  directionExample: '(1, 0, 0)',
  checkShape: checkShape3D,
  writeShape: writeShape3D,
};
