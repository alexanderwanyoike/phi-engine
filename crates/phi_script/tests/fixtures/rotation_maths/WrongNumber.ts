import { Euler, Quaternion, Vector3 } from "phi-engine/math";
import { Component } from "phi-engine/scene";

/** Gives a number that is not finite to the call that `call` names. */
export class WrongNumber extends Component {
  public call = "";

  override onUpdate(_dt: number): void {
    try {
      this.runCall();
    } catch (error) {
      if (!(error instanceof Error)) throw error;
      throw new Error(`${error.name}: ${error.message}`);
    }
  }

  private runCall(): void {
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
      case "Euler.fromDegrees":
        Euler.fromDegrees(Number.NaN, 0, 0);
        break;
      case "Transform3D.rotateY":
        this.transform3d.rotateY(Number.NaN);
        break;
      case "Quaternion.inverse":
        new Quaternion(0, 0, 0, 0).inverse();
        break;
      case "Quaternion.slerp":
        Quaternion.Identity.slerp(Quaternion.Identity, Number.NaN);
        break;
      case "Quaternion.lookRotation":
        Quaternion.lookRotation(new Vector3(Number.NaN, 0, 0));
        break;
      case "Transform3D.lookAt":
        this.transform3d.lookAt(new Vector3(Number.NaN, 0, 0));
        break;
      case "lookAt beyond finite distance":
        this.transform3d.x = -Number.MAX_VALUE;
        this.transform3d.lookAt(new Vector3(Number.MAX_VALUE, 0, 0));
        break;
      case "write rotation":
        Object.assign(this.transform3d.rotation, { w: 0 });
        break;
      case "write Euler":
        Object.assign(this.transform3d.euler(), { y: 1 });
        break;
      default:
        throw new Error(`${this.call} is not a call of this test`);
    }
  }
}
