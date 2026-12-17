import { Component } from "phi-engine/scene";

/** Sets its x position to 0 in each update. */
export class KeepAtZero extends Component {
  override onUpdate(_dt: number): void {
    this.transform2d.x = 0;
  }
}
