import { Color } from "phi-engine/math";
import { Component, Sprite2D } from "phi-engine/scene";

/** When its z position becomes 1, makes its sprite black once. */
export class RecolourOnSignal extends Component {
  private done = false;

  override onUpdate(_dt: number): void {
    const sprite = this.get(Sprite2D);
    if (this.done || sprite === null || this.transform2d.z !== 1) return;
    this.done = true;
    sprite.color = Color.Black.clone();
  }
}
