import { Color } from "phi-engine/math";
import { Component, Sprite2D } from "phi-engine/scene";

/**
 * When its z position becomes 1, gives its sprite no colour for one update, so the comparison
 * of the flush fails after the entities before it.
 */
export class BreakComparisonOnSignal extends Component {
  private broken = false;

  override onUpdate(_dt: number): void {
    const sprite = this.get(Sprite2D);
    if (sprite === null) return;
    if (this.broken) {
      sprite.color = Color.White.clone();
    } else if (this.transform2d.z === 1) {
      this.broken = true;
      Reflect.set(sprite, "color", undefined);
    }
  }
}
