import { Vector2 } from 'phi-engine/math';
import { CharacterBody2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Lands, changes to floating, and moves down into the floor again in the first step. */
export class FloatingFloorProbe extends Component {
  private ran = false;

  override onFixedUpdate(): void {
    if (this.ran) return;
    this.ran = true;
    const body = this.get(CharacterBody2D);
    if (!body) throw new Error('Expected a 2D character.');
    body.velocity = new Vector2(0, -1);
    body.moveAndSlide();
    if (!body.isOnFloor()) throw new Error('Expected a grounded character on the floor.');
    body.motionMode = 'floating';
    if (!body.isOnFloor()) throw new Error('Expected the last result until the next move.');
    body.velocity = new Vector2(0, -1);
    body.moveAndSlide();
    if (body.isOnFloor() || body.isOnCeiling()) {
      throw new Error('Expected no floor and no ceiling for a floating character.');
    }
    if (!body.isOnWall()) throw new Error('Expected the floor to be a wall.');
    if (body.velocity.y !== -1) throw new Error(`Expected the same velocity. It got ${body.velocity.y}.`);
  }
}
