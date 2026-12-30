import { Body2D, Body3D } from 'phi-engine/physics';
import type { Entity } from 'phi-engine/scene';

/** Throws when the entity does not have only the body of this dimension. */
export function expectClass(entity: Entity, dimension: 2 | 3, situation: string): void {
  const found = [entity.get(Body2D) && 2, entity.get(Body3D) && 3].filter(Boolean);
  if (found.length !== 1 || found[0] !== dimension) {
    throw new Error(`${situation} needs a ${dimension}D body. It has [${found.join(', ')}].`);
  }
}
