import { Body2D } from "phi-engine/physics";
import { Component, PointLight } from "phi-engine/scene";

/**
 * Puts these values of the entity with the tag "target" in its own transform: the x position in
 * x, 1 or -1 for `visible` in y, the light intensity (-1 with no light) in z, and the y velocity
 * of the body in the rotation.
 */
export class TargetValuesReporter extends Component {
  override onUpdate(_dt: number): void {
    const [target] = this.scene.findByTag("target");
    if (target === undefined) return;
    this.transform2d.x = target.transform2d.x;
    this.transform2d.y = target.visible ? 1 : -1;
    this.transform2d.z = target.get(PointLight)?.intensity ?? -1;
    this.transform2d.rotation = target.get(Body2D)?.linearVelocity.y ?? 0;
  }
}
