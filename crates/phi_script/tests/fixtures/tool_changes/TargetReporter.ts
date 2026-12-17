import { Component } from "phi-engine/scene";

/** Puts the x position of the entity with the tag "target" in its own x position. */
export class TargetReporter extends Component {
  override onUpdate(_dt: number): void {
    const [target] = this.scene.findByTag("target");
    if (target !== undefined) {
      this.transform2d.x = target.transform2d.x;
    }
  }
}
