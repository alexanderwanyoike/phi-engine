import { Component } from "phi-engine/scene";

import { bone } from "./bone";

/** When its z position becomes 1, sets the y position of the bone to 7 one time, with no read before. */
export class WriteOnSignal extends Component {
  private written = false;

  override onUpdate(_dt: number): void {
    if (this.written || this.transform3d.z !== 1) return;
    this.written = true;
    bone(this.scene).transform3d.y = 7;
  }
}
