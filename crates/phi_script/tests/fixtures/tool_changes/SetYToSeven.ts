import { Component } from "phi-engine/scene";

/** Sets its y position to 7 in each update. */
export class SetYToSeven extends Component {
  override onUpdate(_dt: number): void {
    this.transform2d.y = 7;
  }
}
