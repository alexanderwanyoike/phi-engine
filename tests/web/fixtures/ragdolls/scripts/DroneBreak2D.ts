import { Vector2 } from 'phi-engine/math';
import { Joint2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { BREAK_STEP, sway } from './sway';

/** The 2D form of `DroneBreak`. */
export class DroneBreak2D extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    const { x, y } = this.transform2d.position;
    const start = x - sway(this.steps);
    this.steps += 1;
    this.transform2d.position = new Vector2(start + sway(this.steps), y);
    const joint = this.entity.findChild('Panel 2D')?.get(Joint2D);
    if (joint && this.steps === BREAK_STEP) joint.enabled = false;
  }
}
