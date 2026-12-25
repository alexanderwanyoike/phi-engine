import { Vector2 } from 'phi-engine/math';
import { CharacterBody2D, Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** A ghost floats to the player through walls and crates. A touch sends it back to its start. */
export class Ghost extends Component {
  public speed = 4.0;

  private start = new Vector2();

  override onStart(): void {
    this.start = this.transform2d.position;
  }

  override onFixedUpdate(): void {
    const body = this.get(CharacterBody2D);
    const player = this.scene.findByName('Player');
    if (!body || !player) return;

    const toPlayer = player.transform2d.position.sub(this.transform2d.position);
    body.velocity = toPlayer.normalized().scale(this.speed);
    body.moveAndSlide();

    if (body.getSlideCollisionCount() > 0) {
      this.transform2d.position = this.start;
      Physics2D.resetPhysicsInterpolation(this.entity);
    }
  }
}
