import { Component } from "phi-engine/scene";

/** Fails in its eighth frame update, so a run of fewer frames ends with no error. */
export class FailAtUpdate8 extends Component {
  private updates = 0;

  override onUpdate(_dt: number): void {
    this.updates += 1;
    if (this.updates === 8) throw new Error("The run went past frame 7");
  }
}
