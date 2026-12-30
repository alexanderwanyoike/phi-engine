import { PhysicsRig } from 'phi-engine/physics';
import type { Entity } from 'phi-engine/scene';

export const EnemyRig = PhysicsRig.of('assets/models/rig.glb');

/** The rig of the model `Body` below the entity. */
export function rigOf(enemy: Entity | null): PhysicsRig<'assets/models/rig.glb'> | null {
  return enemy?.findChild('Body')?.get(EnemyRig) ?? null;
}
