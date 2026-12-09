import { Euler, Quaternion } from "phi-engine/math";
import { Component } from "phi-engine/scene";

/**
 * Sets the rotation to the four numbers of `rotation`. Then it copies x, y and z of the rotation
 * that it reads back to the position, w to the x scale, and the yaw to the y scale.
 */
export class SetAndRead extends Component {
  public rotation: number[] = [];

  override onStart(): void {
    const [x, y, z, w] = this.rotation;
    this.transform3d.rotation = new Quaternion(x, y, z, w);
    const read = this.transform3d.rotation;
    const yaw = Euler.fromQuaternion(read).y;
    Object.assign(this.transform3d, { x: read.x, y: read.y, z: read.z, scaleX: read.w, scaleY: yaw });
  }
}
