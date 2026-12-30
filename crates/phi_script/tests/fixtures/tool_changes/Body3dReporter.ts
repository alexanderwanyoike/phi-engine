import { Body3D } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

/**
 * Puts the x position of the entity with the tag "body 3d" in its own x position, and the y
 * velocity of its body in its own y position.
 */
export class Body3dReporter extends Component {
  override onUpdate(_dt: number): void {
    const [target] = this.scene.findByTag("body 3d");
    if (target === undefined) return;
    this.transform2d.x = target.transform3d.x;
    this.transform2d.y = target.get(Body3D)?.linearVelocity.y ?? -1;
  }
}
