import { Component } from "phi-engine/scene";

/** When its z position becomes 1, sets its x position to 5 and throws once. */
export class ThrowOnSignal extends Component {
  private thrown = false;

  override onUpdate(_dt: number): void {
    if (this.thrown || this.transform2d.z !== 1) return;
    this.thrown = true;
    this.transform2d.x = 5;
    throw new Error("The test asked for one error.");
  }
}
