import { Component } from "phi-engine/scene";

/** Counts its updates in its x position and its fixed updates in its y position. */
export class UpdateCounter extends Component {
  override onFixedUpdate(_dt: number): void {
    this.transform2d.y += 1;
  }

  override onUpdate(_dt: number): void {
    this.transform2d.x += 1;
  }
}
