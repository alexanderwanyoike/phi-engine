import { Component } from "phi-engine/scene";
import { Button, Layer, Text } from "phi-engine/ui";

/** A button with its label, and a text with the label and the number of presses. */
export class MenuButton extends Component {
  label = "";

  top = 0;

  private presses = 0;

  override onStart(): void {
    const count = new Text(`${this.label} 0`);
    const button = new Button(this.label, () => {
      this.presses += 1;
      count.text = `${this.label} ${this.presses}`;
    });
    this.ui.add(new Layer({ offset: [0, this.top] }, [button, count]));
  }
}
