import { Component } from "phi-engine/scene";

import { bone } from "./bone";

/** Reads the bone only when its own z position becomes 1, and puts the x position of the bone in its x position. */
export class ReadOnSignal extends Component {
  override onUpdate(_dt: number): void {
    if (this.transform3d.z === 1) this.transform3d.x = bone(this.scene).transform3d.x;
  }
}
