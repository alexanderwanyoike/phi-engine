import { Component } from "phi-engine/scene";
import { holdPhysicsData, type HeldPhysicsData, type PhysicsDataName } from "./HeldPhysicsData";

/**
 * Puts the field of the agent in x of the witness in each fixed step, and -1 for no component. It
 * changes its own field one time at the start. After a removal it writes to the old object.
 */
export class PhysicsDataReader extends Component {
  public data: PhysicsDataName = "body";

  private first: HeldPhysicsData | null = null;

  override onFixedUpdate(): void {
    const current = holdPhysicsData[this.data](this.entity);
    if (!this.first) {
      this.first = current;
      this.first?.setScriptField(0.25);
    }
    if (!current) this.first?.setScriptField(0.75);
    const witness = this.scene.findByName("Witness");
    if (witness) witness.transform3d.x = current?.agentField() ?? -1;
  }
}
