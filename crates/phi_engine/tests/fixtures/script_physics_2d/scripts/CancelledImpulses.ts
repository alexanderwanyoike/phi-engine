import { Vector2 } from 'phi-engine/math';
import { Body2D, Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class CancelledImpulses extends Component {
  override onStart(): void {
    const body = this.get(Body2D);
    if (!body) throw new Error('The crate needs a 2D body.');
    Physics2D.applyImpulse(this.entity, new Vector2(3, 0));
    body.kind = 'static';
    const removed = this.scene.spawn({ transform2d: {}, body: { kind: 'dynamic' } });
    Physics2D.applyImpulse(removed, new Vector2(2, 0));
    removed.destroy();
  }
}
