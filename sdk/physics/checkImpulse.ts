import type { Entity } from '../scene/Entity';
import { Body2D } from './Body2D';
import { Body3D } from './Body3D';
import { wrongDimensionError } from './wrongDimensionError';

const services = {
  Physics: {
    dimension: '3D',
    otherDimension: '2D',
    example: 'Vector3, such as new Vector3(0, 1, 0)',
  },
  Physics2D: {
    dimension: '2D',
    otherDimension: '3D',
    example: 'Vector2, such as new Vector2(0, 1)',
  },
} as const;

function bodyOf(entity: Entity, dimension: '2D' | '3D'): Body2D | Body3D | null {
  return dimension === '2D' ? entity.get(Body2D) : entity.get(Body3D);
}

function isFinite32(number: number): boolean {
  return Number.isFinite(Math.fround(number));
}

/** Throws at the script call when the impulse cannot go to a body of the service. */
export function checkImpulse(
  service: keyof typeof services,
  entity: Entity,
  numbers: readonly number[],
  point: readonly number[] | undefined,
): void {
  const { dimension, otherDimension, example } = services[service];
  const call = `${service}.applyImpulse`;
  if (bodyOf(entity, otherDimension)) throw wrongDimensionError(service, 'applyImpulse', entity);
  const body = bodyOf(entity, dimension);
  if (!entity.isAlive || body?.kind !== 'dynamic') {
    throw new RangeError(
      `${call} needs a live ${dimension} entity, such as a crate with Body${dimension}.kind = 'dynamic'. ` +
        `It got entity ${entity.id} (body ${body?.kind ?? 'none'}, live ${entity.isAlive}).`,
    );
  }
  if (!numbers.every(isFinite32)) {
    throw new RangeError(`${call} needs a finite ${example}. It got (${numbers.join(', ')}).`);
  }
  if (point && !point.every(isFinite32)) {
    throw new RangeError(
      `${call} needs a finite point, such as hit.point. It got (${point.join(', ')}).`,
    );
  }
}
