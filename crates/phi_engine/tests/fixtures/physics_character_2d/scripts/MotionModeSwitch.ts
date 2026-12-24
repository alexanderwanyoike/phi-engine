import { CharacterBody2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Makes its character float in the first frame and makes it grounded again in the third. */
export class MotionModeSwitch extends Component {
  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    const body = this.get(CharacterBody2D);
    if (!body) throw new Error('Expected a 2D character.');
    if (this.frame === 1) body.motionMode = 'floating';
    if (this.frame === 3) body.motionMode = 'grounded';
  }
}
