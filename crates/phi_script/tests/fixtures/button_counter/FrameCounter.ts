import { Component } from "phi-engine/scene";
import { countButtons } from "./countButtons";

/** Counts what `onUpdate` sees of the buttons. */
export class FrameCounter extends Component {
  override onUpdate(_dt: number): void {
    countButtons(this.transform2d);
  }
}
