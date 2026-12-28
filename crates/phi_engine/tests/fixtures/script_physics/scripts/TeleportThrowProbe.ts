import { Vector3 } from "phi-engine/math";
import { Body3D, Physics } from "phi-engine/physics";
import { Component, type Entity } from "phi-engine/scene";

const SPEED = 3;
const RELEASE_STEP = 4;

/** Moves a hand to the right. In one fixed step, the hand teleports up and lets the box go. */
export class TeleportThrowProbe extends Component {
  private hand: Entity | null = null;

  private box: Entity | null = null;

  private steps = 0;

  override onStart(): void {
    this.hand = this.scene.spawn({ name: "Hand", transform3d: { y: 8 }, body: { kind: "kinematic" } });
    this.box = this.scene.spawn({
      name: "Box",
      transform3d: { x: 1 },
      body: { kind: "kinematic", gravityScale: 0 },
      collider3d: { shape: { kind: "box", halfExtents: new Vector3(0.25, 0.25, 0.25) } },
    });
    this.box.setParent(this.hand, { keepWorldTransform: false });
  }

  override onFixedUpdate(dt: number): void {
    const body = this.box?.get(Body3D);
    if (!this.hand || !this.box || !body) throw new Error("The probe needs a hand and a box.");
    this.steps += 1;
    this.hand.transform3d.x += SPEED * dt;
    if (this.steps !== RELEASE_STEP) return;
    this.hand.transform3d.y = 40;
    Physics.resetPhysicsInterpolation(this.hand);
    this.box.setParent(null);
    body.kind = "dynamic";
  }
}
