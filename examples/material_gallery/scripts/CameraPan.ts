import { Input } from 'phi-engine/input';
import { Camera } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';

/** Moves the 2D camera with `pan_x`, so the hills of the sky move slower than the sprites. */
export class CameraPan extends Component {
  public unitsPerSecond = 4;

  override onUpdate(dt: number): void {
    const { x, y } = Camera.main2D.position;
    const move = Input.axis('pan_x') * this.unitsPerSecond * dt;
    if (move !== 0) Camera.set2D(x + move, y);
  }
}
