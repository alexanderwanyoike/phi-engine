import { Component } from "phi-engine/scene";

/** Shows its entity in each update. */
export class KeepVisible extends Component {
  override onUpdate(): void {
    this.entity.visible = true;
  }
}
