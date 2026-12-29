import { Vector2, Vector3 } from 'phi-engine/math';
import { Physics2D } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';

/** Goes to the right for 60 steps and back for 60 steps, by exact steps of 1/32. */
function sway(step: number): number {
  const phase = step % 120;
  return (phase < 60 ? phase : 120 - phase) / 32;
}

/** Moves a kinematic body to the side and back. The bodies on its joints follow it. */
class Sway extends Component {
  private step = 0;

  override onFixedUpdate(): void {
    const { x, y, z } = this.transform3d.position;
    const start = x - sway(this.step);
    this.step += 1;
    this.transform3d.position = new Vector3(start + sway(this.step), y, z);
  }
}

/** The same motion in 2D. */
class Sway2D extends Component {
  private step = 0;

  override onFixedUpdate(): void {
    const { x, y } = this.transform2d.position;
    const start = x - sway(this.step);
    this.step += 1;
    this.transform2d.position = new Vector2(start + sway(this.step), y);
  }
}

/** Pushes the sprite body down the steps in the first step. */
class Push extends Component {
  private isPushed = false;

  override onFixedUpdate(): void {
    if (this.isPushed) return;
    this.isPushed = true;
    Physics2D.applyImpulse(this.entity, new Vector2(400, 0), new Vector2(0, 1.4));
  }
}

registerComponents({ Sway, Sway2D, Push });
