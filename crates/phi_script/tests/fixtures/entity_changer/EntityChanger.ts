import { Time } from "phi-engine/game";
import { Quaternion } from "phi-engine/math";
import { Component, Mesh3D, PointLight, SpotLight, Sprite2D } from "phi-engine/scene";

function fieldChanges(data: object, fields: string[]): Array<() => void> {
  return fields.map((field) => () => Object.assign(data, { [field]: 0.375 }));
}

/** Changes one field in each frame, starting with frame 2. */
export class EntityChanger extends Component {
  private readonly changes: Array<() => void> = [];

  override onStart(): void {
    const { transform2d, transform3d } = this;
    const sprite2d = this.get(Sprite2D);
    const mesh3d = this.get(Mesh3D);
    const pointLight = this.get(PointLight);
    const spotLight = this.get(SpotLight);
    if (!sprite2d || !mesh3d || !pointLight || !spotLight) throw new Error("The entity needs all its data");

    // A quaternion does not change, so each change of a rotation number makes a new rotation.
    const rotationChanges = [0, 1, 2, 3].map((index) => () => {
      const numbers = transform3d.rotation.toArray();
      numbers[index] = 0.375;
      transform3d.rotation = new Quaternion(...numbers);
    });
    this.changes.push(
      ...fieldChanges(transform2d, ["x", "y", "rotation", "scaleX", "scaleY", "z"]),
      ...fieldChanges(sprite2d.color, ["r", "g", "b", "a"]),
      ...fieldChanges(sprite2d, ["emissive"]),
      ...fieldChanges(transform3d, ["x", "y", "z"]),
      ...rotationChanges,
      ...fieldChanges(transform3d, ["scaleX", "scaleY", "scaleZ"]),
      ...fieldChanges(mesh3d.albedo, ["r", "g", "b", "a"]),
      ...fieldChanges(mesh3d, ["metallic", "roughness"]),
      ...fieldChanges(mesh3d.emissive, ["r", "g", "b", "a"]),
      ...fieldChanges(mesh3d, ["emissiveStrength"]),
      ...fieldChanges(pointLight.color, ["r", "g", "b", "a"]),
      ...fieldChanges(pointLight, ["intensity", "radius"]),
      ...fieldChanges(spotLight.color, ["r", "g", "b", "a"]),
      ...fieldChanges(spotLight, ["intensity", "range", "innerAngle", "outerAngle"]),
    );
    this.changes.push(
      () => { sprite2d.shape = "ring"; },
      () => { sprite2d.visible = false; },
      () => { mesh3d.shape = "sphere"; },
      () => { mesh3d.visible = false; },
      () => { spotLight.shadows = false; }
    );
  }

  override onUpdate(_dt: number): void {
    this.changes[Time.frame - 2]?.();
  }
}
