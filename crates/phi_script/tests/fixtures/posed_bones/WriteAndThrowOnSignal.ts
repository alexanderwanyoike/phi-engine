import { Component } from "phi-engine/scene";

import { bone } from "./bone";

/** When its z position becomes 1, sets the y position of the bone to 7 and throws one time. */
export class WriteAndThrowOnSignal extends Component {
  private thrown = false;

  override onUpdate(_dt: number): void {
    if (this.thrown || this.transform3d.z !== 1) return;
    this.thrown = true;
    bone(this.scene).transform3d.y = 7;
    throw new Error("The test asked for one error.");
  }
}
