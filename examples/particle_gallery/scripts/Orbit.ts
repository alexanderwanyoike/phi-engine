import { Time } from 'phi-engine/game';
import { Component } from 'phi-engine/scene';

/** Moves the entity on a circle around its start place, so its trail draws a ribbon. */
export class Orbit extends Component {
  public radius = 1;

  public turnsPerSecond = 0.5;

  /** Moves the 2D transform in place of the 3D transform. */
  public flat = false;

  private centre = { x: 0, y: 0 };

  override onStart(): void {
    const { x, y } = this.flat ? this.transform2d : this.transform3d;
    this.centre = { x, y };
  }

  override onUpdate(): void {
    const angle = Time.elapsed * this.turnsPerSecond * 2 * Math.PI;
    const transform = this.flat ? this.transform2d : this.transform3d;
    transform.x = this.centre.x + Math.cos(angle) * this.radius;
    transform.y = this.centre.y + Math.sin(angle) * this.radius;
  }
}
