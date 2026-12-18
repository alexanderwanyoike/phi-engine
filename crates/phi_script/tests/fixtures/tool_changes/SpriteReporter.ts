import { Component, Sprite2D } from "phi-engine/scene";

/** Puts the red part of its sprite colour, read through a kept reference, in its x position. */
export class SpriteReporter extends Component {
  private sprite: Sprite2D | null = null;

  override onStart(): void {
    this.sprite = this.get(Sprite2D);
  }

  override onUpdate(_dt: number): void {
    if (this.sprite) this.transform2d.x = this.sprite.color.r;
  }
}
