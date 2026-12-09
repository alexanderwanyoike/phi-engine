import { Quaternion } from "phi-engine/math";
import { Component } from "phi-engine/scene";

/** Sets the rotation to the four numbers of `rotation`, and the x position to 1. */
export class SetRotation extends Component {
  public rotation: number[] = [];

  override onStart(): void {
    const [x, y, z, w] = this.rotation;
    this.transform3d.rotation = new Quaternion(x, y, z, w);
    this.transform3d.x = 1;
  }
}
