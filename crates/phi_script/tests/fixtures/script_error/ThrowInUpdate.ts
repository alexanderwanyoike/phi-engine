import { Time } from "phi-engine/game";
import { Component } from "phi-engine/scene";

/** Causes an error in the frame updates of frames 3 to 8. The fixed updates have no error. */
export class ThrowInUpdate extends Component {
  override onUpdate(_dt: number): void {
    if (Time.frame >= 3 && Time.frame <= 8) throw new Error("This error is part of the test");
  }
}
