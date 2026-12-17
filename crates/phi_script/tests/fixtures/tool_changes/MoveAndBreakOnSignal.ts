import { Color } from "phi-engine/math";
import { Component, Sprite2D } from "phi-engine/scene";

/**
 * When its z position becomes 1, sets its x position to 5 and gives its sprite no colour for one
 * update, so the comparison fails after it read the new position.
 */
export class MoveAndBreakOnSignal extends Component {
  private broken = false;

  override onUpdate(_dt: number): void {
    const sprite = this.get(Sprite2D);
    if (sprite === null) return;
    if (this.broken) {
      sprite.color = Color.White.clone();
    } else if (this.transform2d.z === 1) {
      this.broken = true;
      this.transform2d.x = 5;
      Reflect.set(sprite, "color", undefined);
    }
  }
}
