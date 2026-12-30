import { Vector2, Vector3 } from 'phi-engine/math';
import {
  CharacterBody2D,
  CharacterBody3D,
  type SlideCollision2D,
  type SlideCollision3D,
} from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';

export class PlatformPlayer extends Component {
  override onFixedUpdate(dt: number): void {
    const body = this.get(CharacterBody2D);
    if (!body) return;
    body.velocity.y -= 24 * dt;
    body.velocity = body.velocity.add(Vector2.Up);
    const hitSomething: boolean = body.moveAndSlide();
    const hit: SlideCollision2D | null = body.getSlideCollision(0);
    if (hitSomething && hit) this.entity.name = hit.entity.name;
    if (body.isOnFloor() || body.isOnWall() || body.isOnCeiling()) {
      this.transform2d.position = body.getFloorNormal().add(body.getWallNormal());
    }
    const count: number = body.getSlideCollisionCount();
    this.transform2d.x = count;
  }
}

export function rejectWrongVelocities(entity: Entity): void {
  const body2d = entity.get(CharacterBody2D);
  const body3d = entity.get(CharacterBody3D);
  if (!body2d || !body3d) return;
  // @ts-expect-error A 2D character needs a Vector2 velocity.
  body2d.velocity = new Vector3(1, 0, 0);
  // @ts-expect-error A 3D character needs a Vector3 velocity.
  body3d.velocity = new Vector2(1, 0);
}

export function rejectWrongNormal(body: CharacterBody2D): Vector3 {
  // @ts-expect-error A 2D normal is a Vector2.
  return body.getFloorNormal();
}

export function rejectWrongCollision(body: CharacterBody2D): SlideCollision3D | null {
  // @ts-expect-error A 2D slide collision has Vector2 values.
  return body.getSlideCollision(0);
}
