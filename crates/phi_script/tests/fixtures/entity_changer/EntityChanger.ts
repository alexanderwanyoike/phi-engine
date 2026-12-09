import { Time } from "phi-engine/game";
import { Component } from "phi-engine/scene";

/** Changes one field in each frame, starting with frame 2. */
export class EntityChanger extends Component {
  private readonly changes: Array<() => void> = [];

  override onStart(): void {
    const { transform2d, sprite2d, transform3d, mesh3d, pointLight, spotLight } = this;
    if (!sprite2d || !mesh3d || !pointLight || !spotLight) throw new Error("The entity needs all its data");

    const numbers: Array<[object, string[]]> = [
      [transform2d, ["x", "y", "rotation", "scaleX", "scaleY", "z"]],
      [sprite2d.color, ["r", "g", "b", "a"]],
      [sprite2d, ["emissive"]],
      [transform3d, ["x", "y", "z", "rotX", "rotY", "rotZ", "scaleX", "scaleY", "scaleZ"]],
      [mesh3d.albedo, ["r", "g", "b", "a"]],
      [mesh3d, ["metallic", "roughness"]],
      [mesh3d.emissive, ["r", "g", "b", "a"]],
      [mesh3d, ["emissiveStrength"]],
      [pointLight.color, ["r", "g", "b", "a"]],
      [pointLight, ["intensity", "radius"]],
      [spotLight.color, ["r", "g", "b", "a"]],
      [spotLight, ["intensity", "range", "innerAngle", "outerAngle"]],
    ];
    for (const [data, fields] of numbers) {
      for (const field of fields) {
        this.changes.push(() => Object.assign(data, { [field]: 0.375 }));
      }
    }
    this.changes.push(
      () => { sprite2d.shape = "quad"; },
      () => { sprite2d.visible = false; },
      () => { sprite2d.image = "assets/images/sheet.png"; },
      () => { sprite2d.region = { x: 0, y: 0, width: 2, height: 2 }; },
      () => { sprite2d.filter = "pixelated"; },
      () => { mesh3d.shape = "sphere"; },
      () => { mesh3d.visible = false; },
      () => { spotLight.shadows = false; }
    );
  }

  override onUpdate(_dt: number): void {
    this.changes[Time.frame - 2]?.();
  }
}
