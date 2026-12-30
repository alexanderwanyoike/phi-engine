import { Vector2 } from 'phi-engine/math';
import { Collider2D, Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Pushes its crate, and a new body that has no collider and a mass of 1. */
export class ImpulseByMass extends Component {
  override onStart(): void {
    const light = this.scene.spawn({
      name: 'Light',
      transform2d: { x: 10 },
      body: { kind: 'dynamic', gravityScale: 0 },
    });
    Physics2D.applyImpulse(light, new Vector2(3, 0));
    const collider = this.get(Collider2D);
    if (!collider) throw new Error('The crate needs a 2D collider.');
    collider.density = 2;
    Physics2D.applyImpulse(this.entity, new Vector2(4, 0));
  }
}
