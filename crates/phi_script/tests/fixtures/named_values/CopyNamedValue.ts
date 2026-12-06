import { Color, Vector2, Vector3 } from "phi-engine/math";
import { Component } from "phi-engine/scene";

const NAMED_VALUES: Record<string, Vector2 | Vector3 | Color> = {
  "Vector2.Zero": Vector2.Zero,
  "Vector2.One": Vector2.One,
  "Vector2.Right": Vector2.Right,
  "Vector2.Up": Vector2.Up,
  "Vector3.Zero": Vector3.Zero,
  "Vector3.One": Vector3.One,
  "Vector3.Up": Vector3.Up,
  "Color.White": Color.White,
  "Color.Black": Color.Black,
};

/**
 * Copies the named value that `value` names to the entity: a Vector2 to transform2d, a Vector3
 * to transform3d and a Color to sprite2d.
 */
export class CopyNamedValue extends Component {
  public value = "";

  override onUpdate(_dt: number): void {
    const named = NAMED_VALUES[this.value];
    if (named === undefined) throw new Error(`${this.value} is not a named value`);
    if (!this.sprite2d) throw new Error("The entity needs a sprite");
    if (named instanceof Vector2) this.transform2d.position = named;
    if (named instanceof Vector3) this.transform3d.position = named;
    if (named instanceof Color) this.sprite2d.color = named.clone();
  }
}
