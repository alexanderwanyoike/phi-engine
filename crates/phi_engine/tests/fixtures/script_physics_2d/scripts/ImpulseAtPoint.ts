import { Vector2 } from 'phi-engine/math';
import { Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Finds its crate with a ray from the left, a quarter of a unit above the centre, and pushes it there. */
export class ImpulseAtPoint extends Component {
  override onStart(): void {
    const { x, y } = this.transform2d.position;
    const hit = Physics2D.intersectRay(new Vector2(x - 3, y + 0.25), new Vector2(1, 0), 6);
    if (hit?.entity !== this.entity) throw new Error('The ray must hit the crate.');
    Physics2D.applyImpulse(hit.entity, new Vector2(3, 0), hit.point);
  }
}
