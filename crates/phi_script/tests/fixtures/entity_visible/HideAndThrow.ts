import { Component } from "phi-engine/scene";

/** Hides its entity and throws in the first update. */
export class HideAndThrow extends Component {
  private thrown = false;

  override onUpdate(): void {
    if (this.thrown) return;
    this.thrown = true;
    this.entity.visible = false;
    throw new Error("The test asked for one error.");
  }
}
