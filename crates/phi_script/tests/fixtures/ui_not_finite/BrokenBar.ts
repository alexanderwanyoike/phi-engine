import { Component } from "phi-engine/scene";
import { Bar, Layer } from "phi-engine/ui";

/** Shows a bar, and then gives it a value that is not a number. */
export class BrokenBar extends Component {
  private readonly oil = new Bar();

  override onStart(): void {
    this.ui.add(new Layer({}, [this.oil]));
  }

  override onUpdate(_dt: number): void {
    this.oil.value = Number.NaN;
  }
}
