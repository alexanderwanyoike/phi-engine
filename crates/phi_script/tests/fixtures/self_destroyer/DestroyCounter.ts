import { Component } from "phi-engine/scene";
import { SelfDestroyer } from "./SelfDestroyer";

/** Puts the number of onDestroy() calls of SelfDestroyer in its x position. */
export class DestroyCounter extends Component {
  override onUpdate(_dt: number): void {
    this.transform2d.x = SelfDestroyer.destroyed;
  }
}
