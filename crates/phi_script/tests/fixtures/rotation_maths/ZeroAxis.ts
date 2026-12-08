import { Quaternion, Vector3 } from "phi-engine/math";
import { Component } from "phi-engine/scene";

/** Makes a rotation around an axis with no length. */
export class ZeroAxis extends Component {
  override onUpdate(_dt: number): void {
    Quaternion.fromAxisAngle(Vector3.Zero, 1);
  }
}
