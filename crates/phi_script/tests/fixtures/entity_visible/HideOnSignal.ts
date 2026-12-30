import { Component } from "phi-engine/scene";

/** Is visible while its z position is 0. */
export class HideOnSignal extends Component {
  override onUpdate(): void {
    this.entity.visible = this.transform2d.z === 0;
  }
}
