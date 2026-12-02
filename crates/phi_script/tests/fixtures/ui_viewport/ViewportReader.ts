import { Component } from "phi-engine/scene";

/** Puts the viewport size in UI units in x and y, its scale in rotation and its text scale in z. */
export class ViewportReader extends Component {
  override onUpdate(_dt: number): void {
    const { width, height, scale, textScale } = this.ui.viewport;
    this.transform2d.x = width;
    this.transform2d.y = height;
    this.transform2d.rotation = scale;
    this.transform2d.z = textScale;
  }
}
