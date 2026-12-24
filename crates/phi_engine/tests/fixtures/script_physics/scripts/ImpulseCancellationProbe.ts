import { Vector3 } from "phi-engine/math";
import { Body3D, Physics } from "phi-engine/physics";
import { Component } from "phi-engine/scene";
import { Time } from "phi-engine/game";

export class ImpulseCancellationProbe extends Component {
  override onFixedUpdate(): void {
    if (Time.frame !== 1) return;
    const body = this.get(Body3D);
    if (!body) throw new Error("The probe needs a body.");
    Physics.applyImpulse(this.entity, new Vector3(3, 0, 0));
    body.kind = "static";
    const removed = this.scene.spawn({
      name: "Cancelled",
      transform3d: { x: 10 },
      body: { kind: "dynamic" },
    });
    Physics.applyImpulse(removed, new Vector3(2, 0, 0));
    removed.destroy();
  }
}
