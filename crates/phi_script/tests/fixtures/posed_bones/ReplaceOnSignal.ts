import { Component, Transform3D } from "phi-engine/scene";

import { bone } from "./bone";

/**
 * Keeps a copy of the transform of the bone at its start. When its z position becomes 1, gives the
 * bone a new transform with the values of that copy one time, with no read before.
 */
export class ReplaceOnSignal extends Component {
  private start: Transform3D | null = null;

  private replaced = false;

  override onStart(): void {
    this.start = new Transform3D(bone(this.scene).transform3d);
  }

  override onUpdate(_dt: number): void {
    if (this.replaced || this.transform3d.z !== 1 || !this.start) return;
    this.replaced = true;
    bone(this.scene).transform3d = new Transform3D(this.start);
  }
}
