import { Component } from "phi-engine";

/** Causes an error in each frame update. */
export class ThrowInUpdate extends Component {
  override onUpdate(_dt: number): void {
    throw new Error("This error is part of the screenshot test");
  }
}
