import { Vector2 } from 'phi-engine/math';
import { CharacterBody2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Floats down at `down` metres in a second, and moves in each step. */
export class Floater extends Component {
  public down = 0;

  override onFixedUpdate(): void {
    const body = this.get(CharacterBody2D);
    if (!body) throw new Error('Expected a 2D character.');
    body.velocity = new Vector2(0, -this.down);
    body.moveAndSlide();
  }
}
