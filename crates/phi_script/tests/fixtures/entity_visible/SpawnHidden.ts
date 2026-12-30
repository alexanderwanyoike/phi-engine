import { Component } from "phi-engine/scene";

/** Spawns entities that are hidden or shown in the blueprint and after the spawn. */
export class SpawnHidden extends Component {
  override onStart(): void {
    const hidden = this.scene.spawn({
      name: "hidden",
      visible: false,
      children: [{ name: "hidden child", visible: false }, { name: "shown child" }],
    });
    if (hidden.visible) throw new Error("the blueprint did not hide the entity");
    this.scene.spawn({ name: "shown later", visible: false }).visible = true;
    this.scene.spawn({ name: "hidden later" }).visible = false;
    this.scene.spawn({ name: "shown", visible: true });
  }
}
