import { physicsRigKey } from '../runtime/internal';

export interface PhysicsRigKey<M extends string> {
  readonly [physicsRigKey]: true;
  readonly model: M;
}

/** @hidden */
export function isPhysicsRigKey(value: unknown): value is PhysicsRigKey<string> {
  return (
    typeof value === 'object' &&
    value !== null &&
    (value as Partial<PhysicsRigKey<string>>)[physicsRigKey] === true
  );
}
