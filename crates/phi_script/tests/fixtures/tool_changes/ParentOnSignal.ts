import { Component } from "phi-engine/scene";

/**
 * When its z position becomes 1, puts the entity `child` under the entity `parent` once. It can
 * then spawn an entity with the name `spawned` under the same parent, or throw.
 */
export class ParentOnSignal extends Component {
  child = "";

  parent = "";

  spawned = "";

  throws = false;

  private done = false;

  override onUpdate(_dt: number): void {
    if (this.done || this.transform2d.z !== 1) return;
    this.done = true;
    const parent = this.scene.findByName(this.parent);
    this.scene.findByName(this.child)?.setParent(parent, { keepWorldTransform: false });
    if (this.spawned) this.scene.spawn({ name: this.spawned, parent });
    if (this.throws) throw new Error("The test asked for one error.");
  }
}
