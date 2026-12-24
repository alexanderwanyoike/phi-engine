import { CharacterBody2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Changes only the floor angle of a character that floats in its scene. */
export class FloorAngleEdit extends Component {
  override onStart(): void {
    const body = this.get(CharacterBody2D);
    if (!body) throw new Error('Expected a 2D character.');
    if (body.motionMode !== 'floating') {
      throw new Error(`Expected the floating mode of the scene. It got ${body.motionMode}.`);
    }
    body.floorMaxAngle = 0.5;
  }
}
