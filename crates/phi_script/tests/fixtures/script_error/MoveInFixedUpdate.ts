import { Component, Time } from "../../../../../sdk";

/** Moves only in the fixed update of frame 3. */
export class MoveInFixedUpdate extends Component {
  override onFixedUpdate(_dt: number): void {
    if (Time.frame === 3) this.transform2d.x = 5;
  }
}
