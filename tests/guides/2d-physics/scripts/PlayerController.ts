// #region fields
import { Input, Press } from 'phi-engine/input';
import { Vector2 } from 'phi-engine/math';
import { CharacterBody2D, Physics2D } from 'phi-engine/physics';
import { Camera } from 'phi-engine/render';
import { Component, type Entity } from 'phi-engine/scene';

export class PlayerController extends Component {
  public speed = 8.0;

  public pushReach = 3.0;

  public pushStrength = 20.0;

  public coins = 0;

  private facing = new Vector2(1, 0);
  // #endregion fields

  // #region move
  override onFixedUpdate(): void {
    const move = Input.vector('move_x', 'move_y');
    if (move.lengthSquared() > 0.01) this.facing = move.normalized();
    const body = this.get(CharacterBody2D);
    if (body) {
      body.velocity = move.scale(this.speed);
      body.moveAndSlide();
    }
  }
  // #endregion move

  override onUpdate(): void {
    // #region push
    if (Input.action('push', Press.WasPressed)) {
      const hit = Physics2D.intersectRay(this.transform2d.position, this.facing, this.pushReach, {
        mask: ['props'],
        exclude: [this.entity],
      });
      if (hit) Physics2D.applyImpulse(hit.entity, this.facing.scale(this.pushStrength));
    }
    // #endregion push
    // #region camera
    const shown = Physics2D.interpolatedPosition(this.entity) ?? this.transform2d.position;
    Camera.set2D(shown.x * 0.5, shown.y * 0.5, { halfHeight: 11 });
    // #endregion camera
  }

  // #region pickup
  override onTriggerEnter(other: Entity): void {
    if (other.tag !== 'coin') return;
    this.coins += 1;
    other.destroy();
  }
  // #endregion pickup
}
