import { Component } from "phi-engine/scene";

import { bone } from "./bone";

/**
 * When its z position becomes 1, reads the bone and throws one time. After that, it puts the x
 * position of the bone in its x position.
 */
export class ReadAndThrowOnSignal extends Component {
  private thrown = false;

  override onUpdate(_dt: number): void {
    if (this.transform3d.z !== 1) return;
    const { x } = bone(this.scene).transform3d;
    if (!this.thrown) {
      this.thrown = true;
      throw new Error("The test asked for one error.");
    }
    this.transform3d.x = x;
  }
}
