import { Component } from "phi-engine/scene";

/** Copies x, y and z of the rotation to the position, and w to the x scale. */
export class CopyRotation extends Component {
  override onUpdate(_dt: number): void {
    const { x, y, z, w } = this.transform3d.rotation;
    Object.assign(this.transform3d, { x, y, z, scaleX: w });
  }
}
