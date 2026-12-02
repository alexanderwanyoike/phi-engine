import { Time } from "phi-engine/game";
import { Component } from "phi-engine/scene";

/** Uses a number that Rust rejects in frame 2, and a correct number from frame 4. */
export class InvalidValue extends Component {
  override onUpdate(_dt: number): void {
    if (Time.frame === 2) this.transform2d.x = Number.NaN;
    if (Time.frame === 4) this.transform2d.x = 1;
  }
}
