import { Input, Press } from "phi-engine/input";
import { Component } from "phi-engine/scene";
import { Layer, Text } from "phi-engine/ui";

/** Shows its label and a count in a text. The action with the name of its label adds one to the count. */
export class StatusLine extends Component {
  label = "";

  private count = 0;

  private line!: Text;

  override onStart(): void {
    this.line = new Text(`${this.label} 0`);
    this.ui.add(new Layer({}, [this.line]));
  }

  override onUpdate(_dt: number): void {
    if (Input.action(this.label, Press.WasPressed)) {
      this.count += 1;
      this.line.text = `${this.label} ${this.count}`;
    }
  }
}
