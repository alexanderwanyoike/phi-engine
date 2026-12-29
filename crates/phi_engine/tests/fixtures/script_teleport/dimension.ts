import { Collider2D, Physics, Physics2D } from 'phi-engine/physics';
import type { Entity, Scene } from 'phi-engine/scene';

export function find(scene: Scene, name: string): Entity {
  const entity = scene.findByName(name);
  if (!entity) throw new Error(`The scene has no ${name}.`);
  return entity;
}

/** Each entity of the scenes has a collider. */
function isFlat(entity: Entity): boolean {
  return entity.get(Collider2D) !== null;
}

export function moveBy(entity: Entity, x: number, y: number): void {
  const transform = isFlat(entity) ? entity.transform2d : entity.transform3d;
  transform.x += x;
  transform.y += y;
}

export function reset(entity: Entity): void {
  if (isFlat(entity)) Physics2D.resetPhysicsInterpolation(entity);
  else Physics.resetPhysicsInterpolation(entity);
}
