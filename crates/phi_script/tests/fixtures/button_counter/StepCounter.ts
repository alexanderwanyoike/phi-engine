import { Component } from "phi-engine/scene";
import { countButtons } from "./countButtons";

/** Counts what `onFixedUpdate` sees of the buttons. */
export class StepCounter extends Component {
  override onFixedUpdate(_dt: number): void {
    countButtons(this.transform2d);
  }
}
