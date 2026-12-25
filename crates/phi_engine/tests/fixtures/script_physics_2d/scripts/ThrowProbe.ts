import { Vector2 } from 'phi-engine/math';
import { Body2D } from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';

const SPEED = 3;
const RELEASE_STEP = 4;

/** Moves a hand to the right. In one fixed step, it takes the box from the hand and lets it go. */
export class ThrowProbe extends Component {
  private hand: Entity | null = null;

  private box: Entity | null = null;

  private steps = 0;

  override onStart(): void {
    this.hand = this.scene.spawn({ name: 'Hand', transform2d: { y: 8 } });
    this.box = this.scene.spawn({
      name: 'Box',
      transform2d: { x: 1 },
      body: { kind: 'kinematic', gravityScale: 0 },
      collider2d: { shape: { kind: 'rectangle', halfExtents: new Vector2(0.25, 0.25) } },
    });
    this.box.setParent(this.hand, { keepWorldTransform: false });
  }

  override onFixedUpdate(dt: number): void {
    const body = this.box?.get(Body2D);
    if (!this.hand || !this.box || !body) throw new Error('The probe needs a hand and a box.');
    this.steps += 1;
    this.hand.transform2d.x += SPEED * dt;
    if (this.steps !== RELEASE_STEP) return;
    this.box.setParent(null);
    body.kind = 'dynamic';
  }
}
