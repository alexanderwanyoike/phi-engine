import { Vector3 } from 'phi-engine/math';
import { CharacterBody3D, type SlideCollision3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class Player extends Component {
  override onFixedUpdate(dt: number): void {
    const body = this.get(CharacterBody3D);
    if (!body) return;
    body.velocity.y -= 9.81 * dt;
    body.velocity = body.velocity.add(Vector3.Up);
    body.moveAndSlide();
    const hit: SlideCollision3D | null = body.getSlideCollision(0);
    if (hit) this.entity.name = hit.entity.name;
    if (body.isOnFloor()) this.transform3d.position = body.getFloorNormal();
    // @ts-expect-error Character velocity needs a Vector3.
    body.velocity = 1;
  }
}
