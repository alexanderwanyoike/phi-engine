import { Component } from "phi-engine/scene";
import { Layer, Text } from "phi-engine/ui";

/** Logs and shows half of an emoji, and moves in the same step. */
export class HalfCharacter extends Component {
  override onStart(): void {
    const line = `Half ${"😀".slice(0, 1)}`;
    this.log(line);
    this.ui.add(new Layer({}, [new Text(line)]));
    this.transform2d.x = 1;
  }
}
