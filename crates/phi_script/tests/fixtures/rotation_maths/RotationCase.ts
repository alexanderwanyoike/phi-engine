import { Euler, type EulerOrder, Quaternion, Vector3 } from "phi-engine/math";
import { Component } from "phi-engine/scene";

const quaternion = (n: number[], at: number) => new Quaternion(n[at], n[at + 1], n[at + 2], n[at + 3]);
const vector = (n: number[], at: number) => new Vector3(n[at], n[at + 1], n[at + 2]);
const quaternionResult = (q: Quaternion) => [q.x, q.y, q.z, q.w];
const eulerResult = (e: Euler) => [e.x, e.y, e.z];

/**
 * Does the rotation maths that `maths` names with the numbers in `inputs`. It puts the result
 * in the position and then the scale of the entity, so that Rust can compare it with glam.
 */
export class RotationCase extends Component {
  public maths = "";

  public order: EulerOrder = "YXZ";

  public inputs: number[] = [];

  override onUpdate(_dt: number): void {
    const result = this.result();
    const [x = 0, y = 0, z = 0, scaleX = 0, scaleY = 0, scaleZ = 0] = result;
    Object.assign(this.transform3d, { x, y, z, scaleX, scaleY, scaleZ });
  }

  private result(): number[] {
    const n = this.inputs;
    switch (this.maths) {
      case "fromEuler":
        return quaternionResult(Quaternion.fromEuler(new Euler(n[0], n[1], n[2], this.order)));
      case "fromEulerDefaultOrder":
        return quaternionResult(Quaternion.fromEuler(new Euler(n[0], n[1], n[2])));
      case "fromDegrees":
        return quaternionResult(Quaternion.fromEuler(Euler.fromDegrees(n[0], n[1], n[2], this.order)));
      case "fromQuaternion":
        return eulerResult(Euler.fromQuaternion(quaternion(n, 0), this.order));
      case "fromQuaternionDefaultOrder":
        return eulerResult(Euler.fromQuaternion(quaternion(n, 0)));
      case "roundTrip": {
        const turned = Quaternion.fromEuler(new Euler(n[0], n[1], n[2], this.order));
        return eulerResult(Euler.fromQuaternion(turned, this.order));
      }
      case "fromAxisAngle":
        return quaternionResult(Quaternion.fromAxisAngle(vector(n, 0), n[3]));
      case "lookRotation":
        return quaternionResult(Quaternion.lookRotation(vector(n, 0), vector(n, 3)));
      case "lookRotationDefaultUp":
        return quaternionResult(Quaternion.lookRotation(vector(n, 0)));
      case "lookExtremeFinite":
        return quaternionResult(Quaternion.lookRotation(new Vector3(10 ** n[0], 0, 0)));
      case "multiply":
        return quaternionResult(quaternion(n, 0).multiply(quaternion(n, 4)));
      case "slerp":
        return quaternionResult(quaternion(n, 0).slerp(quaternion(n, 4), n[8]));
      case "rotate":
        return quaternion(n, 0).rotate(vector(n, 4)).toArray();
      case "inverse":
        return quaternionResult(quaternion(n, 0).inverse());
      case "inverseRotate": {
        const turn = quaternion(n, 0);
        return turn.inverse().rotate(turn.rotate(vector(n, 4))).toArray();
      }
      case "identity":
        return quaternionResult(Quaternion.Identity);
      default:
        throw new Error(`${this.maths} is not a case of this test`);
    }
  }
}
