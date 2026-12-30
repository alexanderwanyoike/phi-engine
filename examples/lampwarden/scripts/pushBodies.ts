import { Vector3 } from 'phi-engine/math';
import { Body3D, type CharacterBody3D, Physics } from 'phi-engine/physics';
import type { Entity } from 'phi-engine/scene';

/**
 * Pushes the dynamic bodies that the character hit in its last `moveAndSlide()`. The force is in
 * newtons and acts along the ground. Returns the speed of these bodies away from the character.
 * `moveAndSlide()` stops the character at a body as at a wall, so add this speed to keep up.
 */
export function pushBodies(character: CharacterBody3D, force: number, dt: number): Vector3 {
  const pushed = new Set<Entity>();
  let speed = new Vector3();
  for (let index = 0; index < character.getSlideCollisionCount(); index += 1) {
    const hit = character.getSlideCollision(index);
    const body = hit?.entity.get(Body3D);
    if (hit && body?.kind === 'dynamic' && !pushed.has(hit.entity)) {
      pushed.add(hit.entity);
      const away = new Vector3(-hit.normal.x, 0, -hit.normal.z);
      Physics.applyImpulse(hit.entity, away.scale(force * dt));
      const { x, z } = body.linearVelocity;
      speed = speed.add(away.scale(Math.max(0, x * away.x + z * away.z)));
    }
  }
  return speed;
}
