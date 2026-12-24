import { Vector2 } from 'phi-engine/math';
import { Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** A new parent in the same phase delays each removal to the end of the phase. */
export class ImpulseBeforeLateRemoval extends Component {
  override onStart(): void {
    const parent = this.scene.spawn({ transform2d: {} });
    this.scene.spawn({ transform2d: {} }).setParent(parent);
    const removed = this.scene.spawn({ transform2d: {}, body: { kind: 'dynamic' } });
    Physics2D.applyImpulse(removed, new Vector2(2, 0));
    removed.destroy();
    this.transform2d.z = 1;
  }
}
