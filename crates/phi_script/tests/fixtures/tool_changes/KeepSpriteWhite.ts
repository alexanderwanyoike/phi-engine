import { Color } from "phi-engine/math";
import { Component, Sprite2D } from "phi-engine/scene";

/** Makes its sprite white in each phase. */
export class KeepSpriteWhite extends Component {
  override onUpdate(_dt: number): void {
    const sprite = this.get(Sprite2D);
    if (sprite) sprite.color = Color.White.clone();
  }
}
