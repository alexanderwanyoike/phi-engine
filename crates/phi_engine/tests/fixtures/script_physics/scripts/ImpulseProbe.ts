import { Time } from "phi-engine/game";
import { Vector3 } from "phi-engine/math";
import { Body3D, Physics } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

export class ImpulseProbe extends Component {
  override onUpdate(): void {
    if (Time.frame === 1) Physics.applyImpulse(this.entity, new Vector3(3, 0, 0));
    const witness = this.scene.findByName("Witness");
    const body = this.get(Body3D);
    if (witness && body) witness.transform3d.z = body.linearVelocity.x;
  }
}
