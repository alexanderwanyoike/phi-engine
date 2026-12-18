import { Component, PointLight, Sprite2D } from "phi-engine/scene";

/** Puts the red part of its sprite colour in x and the depth bias of its point light in y. */
export class SpriteAndBiasReporter extends Component {
  override onUpdate(_dt: number): void {
    this.transform2d.x = this.get(Sprite2D)?.color.r ?? -1;
    this.transform2d.y = this.get(PointLight)?.shadowDepthBias ?? -1;
  }
}
