import { Component } from "phi-engine/scene";

/** Puts the number of items in its x position. */
export class ItemCounter extends Component {
  override onUpdate(_dt: number): void {
    this.transform2d.x = this.scene.findByTag("item").length;
  }
}
