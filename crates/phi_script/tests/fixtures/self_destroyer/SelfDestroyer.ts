import { Component } from "phi-engine/scene";

/** Destroys its own entity in its first update, and counts its onDestroy() calls. */
export class SelfDestroyer extends Component {
  static destroyed = 0;

  override onUpdate(_dt: number): void {
    this.entity.destroy();
  }

  override onDestroy(): void {
    SelfDestroyer.destroyed += 1;
  }
}
