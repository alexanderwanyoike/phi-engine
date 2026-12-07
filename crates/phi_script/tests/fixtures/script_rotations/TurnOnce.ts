import { Euler, Vector3 } from "phi-engine/math";
import { Component } from "phi-engine/scene";

/** Turns the entity once with the Transform3D helper that `helper` names. */
export class TurnOnce extends Component {
  public helper = "";

  public inputs: number[] = [];

  override onStart(): void {
    const [a = 0, b = 0, c = 0] = this.inputs;
    const t = this.transform3d;
    switch (this.helper) {
      case "rotateY":
        t.rotateY(a);
        break;
      case "lookAt":
        t.lookAt(new Vector3(a, b, c));
        break;
      case "setEuler":
        t.setEuler(Euler.fromDegrees(a, b, c));
        break;
      case "euler": {
        const { x, y, z } = t.euler();
        t.position = new Vector3(x, y, z);
        break;
      }
      default:
        throw new Error(`${this.helper} is not a helper of this test`);
    }
  }
}
