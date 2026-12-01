import { Component, Time } from "../../../../../sdk";

/** Changes one value of each type of data in the second frame. */
export class EntityChanger extends Component {
  override onUpdate(_dt: number): void {
    if (Time.frame !== 2) return;
    const { transform2d, sprite2d, transform3d, mesh3d, pointLight } = this;
    transform2d.rotation = 1;
    transform3d.scaleZ = 2;
    if (sprite2d) sprite2d.shape = "ring";
    if (mesh3d) mesh3d.albedo.g = 0.25;
    if (pointLight) pointLight.color.b = 0.5;
  }
}
