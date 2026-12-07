import { Euler, Quaternion, Vector3 } from "phi-engine/math";
import { Component } from "phi-engine/scene";

/** Gives a number that is not finite to the call that `call` names. */
export class WrongNumber extends Component {
  public call = "";

  override onUpdate(_dt: number): void {
    switch (this.call) {
      case "new Quaternion":
        new Quaternion(Number.NaN, 0, 0, 1);
        break;
      case "Quaternion.fromAxisAngle":
        Quaternion.fromAxisAngle(Vector3.Up, Number.POSITIVE_INFINITY);
        break;
      case "new Euler":
        new Euler(0, Number.NaN, 0);
        break;
      default:
        throw new Error(`${this.call} is not a call of this test`);
    }
  }
}
