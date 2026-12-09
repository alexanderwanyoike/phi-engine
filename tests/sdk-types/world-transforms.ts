import type { Entity } from 'phi-engine/scene';

export function readOnlyWorldTransforms(entity: Entity): void {
  const { worldTransform2d, worldTransform3d } = entity;
  // @ts-expect-error Rust supplies the world rotation.
  worldTransform2d.rotation = 0;
  // @ts-expect-error The position belongs to the world snapshot.
  worldTransform3d.position.x = 1;
}
