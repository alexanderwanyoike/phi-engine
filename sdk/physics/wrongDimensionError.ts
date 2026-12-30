import type { Entity } from '../scene/Entity';

const dimensions = { Physics: '3D', Physics2D: '2D' } as const;

/** The error of a call for a body that is in the physics world of the other service. */
export function wrongDimensionError(
  service: keyof typeof dimensions,
  method: 'applyImpulse' | 'resetPhysicsInterpolation',
  entity: Entity,
): RangeError {
  const other = service === 'Physics' ? 'Physics2D' : 'Physics';
  return new RangeError(
    `${service}.${method} needs a ${dimensions[service]} body. ` +
      `Entity ${entity.id} is a ${dimensions[other]} entity. Use ${other}.${method}.`,
  );
}
