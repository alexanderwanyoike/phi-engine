import type { Entity } from '../scene/Entity';
import { Body2D } from './Body2D';
import { Body3D } from './Body3D';

const services = {
  Physics: { dimension: '3D', example: 'Vector3, such as new Vector3(0, 1, 0)' },
  Physics2D: { dimension: '2D', example: 'Vector2, such as new Vector2(0, 1)' },
} as const;

/** Throws at the script call when the impulse cannot go to a body of the service. */
export function checkImpulse(
  service: keyof typeof services,
  entity: Entity,
  numbers: readonly number[],
): void {
  const { dimension, example } = services[service];
  const call = `${service}.applyImpulse`;
  const body = dimension === '2D' ? entity.get(Body2D) : entity.get(Body3D);
  if (!entity.isAlive || body?.kind !== 'dynamic') {
    throw new RangeError(
      `${call} needs a live ${dimension} entity, such as a crate with Body${dimension}.kind = 'dynamic'. ` +
        `It got entity ${entity.id} (body ${body?.kind ?? 'none'}, live ${entity.isAlive}).`,
    );
  }
  if (!numbers.every((number) => Number.isFinite(Math.fround(number)))) {
    throw new RangeError(`${call} needs a finite ${example}. It got (${numbers.join(', ')}).`);
  }
}
