import { Component } from "phi-engine/scene";

/** Causes an error in each frame update. Each later error differs from the first. */
export class ThrowInUpdate extends Component {
  private failedBefore = false;

  override onUpdate(_dt: number): void {
    if (this.failedBefore) throw new TypeError("a later error");
    this.failedBefore = true;
    throw new Error("This error is part of the screenshot test");
  }
}
