import { Color, Vector2, Vector3 } from "phi-engine/math";
import { Sprite2D, type Component } from "phi-engine/scene";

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

export function namedValue(name: string): Vector2 | Vector3 | Color {
  const named = NAMED_VALUES[name];
  if (named === undefined) throw new Error(`${name} is not a named value`);
  return named;
}

/** Copies a Vector2 to transform2d, a Vector3 to transform3d and a Color to sprite2d. */
export function copyToEntity(component: Component, named: Vector2 | Vector3 | Color): void {
  const sprite = component.get(Sprite2D);
  if (!sprite) throw new Error("The entity needs a sprite");
  if (named instanceof Vector2) component.transform2d.position = named;
  if (named instanceof Vector3) component.transform3d.position = named;
  if (named instanceof Color) sprite.color = named.clone();
}
