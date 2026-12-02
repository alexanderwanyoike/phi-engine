import { Component } from "phi-engine/scene";

/** Moves to the right in each frame update. */
export class MoveRight extends Component {
  override onUpdate(dt: number): void {
    this.transform2d.x += dt;
  }
}
