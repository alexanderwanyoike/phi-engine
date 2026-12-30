import { Vector3 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';

/** Moves the hero from side to side, so the tails swing. */
export class Swing extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    this.transform3d.position = new Vector3(0.5 * Math.sin(this.steps / 8), 1, 0);
  }
}
