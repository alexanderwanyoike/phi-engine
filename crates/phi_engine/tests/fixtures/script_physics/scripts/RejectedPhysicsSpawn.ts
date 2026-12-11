import type { Entity } from "phi-engine/scene";
import { Component } from "phi-engine/scene";

export class RejectedPhysicsSpawn extends Component {
  private rejected: Entity | null = null;

  override onStart(): void {
    this.rejected = this.scene.spawn({
      name: "Rejected",
      transform3d: {},
      collider3d: { layers: ["default"] },
      children: [{ name: "RejectedChild", transform3d: {} }],
    });
  }

  override onUpdate(): void {
    const witness = this.scene.findByName("Witness");
    if (witness) {
      witness.transform3d.x = Number(this.scene.findByName("Rejected") !== null);
      witness.transform3d.y =
        Number(this.rejected?.isAlive === true) +
        Number(this.scene.findByName("RejectedChild") !== null);
      witness.transform3d.z = 1;
    }
  }
}
