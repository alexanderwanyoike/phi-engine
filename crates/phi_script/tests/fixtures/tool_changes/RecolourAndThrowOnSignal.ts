import { Color } from "phi-engine/math";
import { Component, Sprite2D } from "phi-engine/scene";

/** When its z position becomes 1, makes its sprite black and throws once. */
export class RecolourAndThrowOnSignal extends Component {
  private thrown = false;

  override onUpdate(_dt: number): void {
    const sprite = this.get(Sprite2D);
    if (this.thrown || sprite === null || this.transform2d.z !== 1) return;
    this.thrown = true;
    sprite.color = Color.Black.clone();
    throw new Error("The test asked for one error.");
  }
}
