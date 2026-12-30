import type { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class Respawn extends Component {
  moveTo(at: Vector3): void {
    this.transform3d.position = at;
    Physics.resetPhysicsInterpolation(this.entity);
  }
}
