import { Time } from "phi-engine/game";
import { Color } from "phi-engine/math";
import { Component } from "phi-engine/scene";

/** Moves and has no colour in frame 2, and has a colour again from frame 3. */
export class InvalidColor extends Component {
  override onUpdate(_dt: number): void {
    if (!this.sprite2d) throw new Error("The entity needs a sprite");
    if (Time.frame === 2) {
      this.transform2d.x = 5;
      Reflect.set(this.sprite2d, "color", undefined);
    }
    if (Time.frame === 3) this.sprite2d.color = Color.White.clone();
  }
}
