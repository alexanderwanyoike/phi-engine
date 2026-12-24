import { Physics, Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

import { find } from './find';

/** A new parent in the same phase delays each removal to the end of the phase. */
export class ResetBeforeLateRemoval extends Component {
  override onStart(): void {
    const parent = this.scene.spawn({ transform2d: {} });
    this.scene.spawn({ transform2d: {} }).setParent(parent);
    const flat = this.scene.spawn({ transform2d: {}, body: { kind: 'dynamic' } });
    const deep = this.scene.spawn({ transform3d: {}, body: { kind: 'dynamic' } });
    Physics2D.resetPhysicsInterpolation(flat);
    Physics.resetPhysicsInterpolation(deep);
    flat.destroy();
    deep.destroy();
    find(this.scene, 'Witness').transform2d.z = 1;
  }
}
