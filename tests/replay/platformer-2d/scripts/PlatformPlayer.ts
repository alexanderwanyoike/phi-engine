import { Input, Press } from 'phi-engine/input';
import { Vector2 } from 'phi-engine/math';
import { CharacterBody2D, Physics2D } from 'phi-engine/physics';
import { Camera } from 'phi-engine/render';
import { Component, type Entity } from 'phi-engine/scene';

/** The platformer player of the HLDD of the 2D physics. */
export class PlatformPlayer extends Component {
  public speed = 6;

  public jumpSpeed = 9;

  public gravity = 24;

  public coins = 0;

  // #region side-view
  override onFixedUpdate(dt: number): void {
    const body = this.get(CharacterBody2D);
    if (!body) return;

    const jumps = body.isOnFloor() && Input.action('jump', Press.WasPressed);
    const vertical = jumps ? this.jumpSpeed : body.velocity.y - this.gravity * dt;
    body.velocity = new Vector2(Input.axis('move_x') * this.speed, vertical);
    body.moveAndSlide();
  }
  // #endregion side-view

  override onTriggerEnter(other: Entity): void {
    if (other.tag !== 'coin') return;
    this.coins += 1;
    other.destroy();
  }

  override onUpdate(_dt: number): void {
    const position = Physics2D.interpolatedPosition(this.entity) ?? this.transform2d.position;
    Camera.set2D(position.x, position.y, { halfHeight: 8 });
  }
}
