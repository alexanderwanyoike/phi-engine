import { Time } from "phi-engine/game";
import { Component, Mesh3D } from "phi-engine/scene";

export class PhysicsPoseProbe extends Component {
  override onFixedUpdate(): void {
    const witness = this.scene.findByName("Witness");
    if (witness) witness.transform3d.y = this.transform3d.y;
    const mesh = this.get(Mesh3D);
    if (Time.frame === 1 && mesh) mesh.albedo.r = 0.4;
  }

  override onUpdate(): void {
    const witness = this.scene.findByName("Witness");
    if (witness) witness.transform3d.x = this.transform3d.y;
    const mesh = this.get(Mesh3D);
    if (mesh) mesh.albedo.r = 0.2 + (Time.frame % 2) * 0.1;
  }
}
