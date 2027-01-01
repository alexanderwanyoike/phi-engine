import { Component } from "phi-engine/scene";

/** Puts `visible` and `isVisibleInTree` of the entity "target" in its x and y position. */
export class VisibleReporter extends Component {
  override onUpdate(): void {
    const target = this.scene.findByName("target");
    if (!target) return;
    this.transform2d.x = target.visible ? 1 : -1;
    this.transform2d.y = target.isVisibleInTree ? 1 : -1;
  }
}
