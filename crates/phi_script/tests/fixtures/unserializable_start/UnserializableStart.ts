import { Camera } from "phi-engine/render";
import { Component } from "phi-engine/scene";

/** Sends a value that JSON cannot hold in the first step, then adds one entity. */
export class UnserializableStart extends Component {
  private added = false;

  override onStart(): void {
    Camera.set2D(BigInt(1) as unknown as number, 0);
  }

  override onUpdate(_dt: number): void {
    if (this.added) return;
    this.added = true;
    this.scene.spawn({ name: "still running" });
  }
}
