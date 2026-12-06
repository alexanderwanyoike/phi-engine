import { Input } from "phi-engine/input";
import { Component } from "phi-engine/scene";

/**
 * Counts what the scripts see of the jump action and the Space key. x counts the frames that
 * show a jump press, y the fixed steps that show a jump press, z the fixed steps that show a
 * jump release, and the rotation the fixed steps with Space down.
 */
export class ButtonCounter extends Component {
  override onFixedUpdate(_dt: number): void {
    if (Input.actionJustPressed("jump")) this.transform2d.y += 1;
    if (Input.actionJustReleased("jump")) this.transform2d.z += 1;
    if (Input.keyDown("space")) this.transform2d.rotation += 1;
  }

  override onUpdate(_dt: number): void {
    if (Input.actionJustPressed("jump")) this.transform2d.x += 1;
  }
}
