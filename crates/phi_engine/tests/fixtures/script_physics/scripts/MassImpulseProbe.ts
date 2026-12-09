import { Vector3 } from "phi-engine/math";
import { Collider3D, Physics } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export class MassImpulseProbe extends Component {
  override onStart(): void {
    const colliderless = this.scene.spawn({
      name: "Colliderless",
      transform3d: { x: 10, y: 4 },
      body: { kind: "dynamic", gravityScale: 0 },
    });
    Physics.applyImpulse(colliderless, new Vector3(3, 0, 0));
    const collider = this.get(Collider3D);
    if (collider) collider.density = 2;
    Physics.applyImpulse(this.entity, new Vector3(4, 0, 0));
  }
}
