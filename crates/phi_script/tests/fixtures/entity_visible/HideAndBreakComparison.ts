import { Color } from "phi-engine/math";
import { Component, Sprite2D } from "phi-engine/scene";

/**
 * Hides its entity in the first update, and gives its sprite no colour until the second one, so
 * the comparison of the first flush fails after it read `visible`.
 */
export class HideAndBreakComparison extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    const sprite = this.get(Sprite2D);
    if (!sprite) return;
    if (this.updates === 1) {
      this.entity.visible = false;
      Reflect.set(sprite, "color", undefined);
    } else {
      sprite.color = Color.White.clone();
    }
  }
}
