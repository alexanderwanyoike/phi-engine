import { Vector3 } from 'phi-engine/math';
import { Joint3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { BREAK_STEP, sway } from './sway';

/** Moves the drone to the side and back, so its panel swings, and breaks the hinge later. */
export class DroneBreak extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    const { x, y, z } = this.transform3d.position;
    const start = x - sway(this.steps);
    this.steps += 1;
    this.transform3d.position = new Vector3(start + sway(this.steps), y, z);
    const joint = this.entity.findChild('Panel')?.get(Joint3D);
    if (joint && this.steps === BREAK_STEP) joint.enabled = false;
  }
}
