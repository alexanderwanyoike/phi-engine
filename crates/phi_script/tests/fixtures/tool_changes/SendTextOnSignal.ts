import { Component } from "phi-engine/scene";

/**
 * When its z position becomes 1, gives its x position a text for one update, so Rust refuses the
 * commands of a step that had no script error.
 */
export class SendTextOnSignal extends Component {
  private sent = false;

  override onUpdate(_dt: number): void {
    if (this.sent) {
      this.transform2d.x = 0;
    } else if (this.transform2d.z === 1) {
      this.sent = true;
      Reflect.set(this.transform2d, "x", "text");
    }
  }
}
