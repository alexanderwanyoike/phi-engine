import type { Entity } from 'phi-engine/scene';

/** The hips of the model `Body` below the entity. */
export function hipsOf(enemy: Entity | null): Entity | null {
  return enemy?.findChild('Body')?.findChild('Armature')?.findChild('Hips') ?? null;
}
