import { Environment } from "phi-engine/render";
import { Component } from "phi-engine/scene";
import { Layer, Text } from "phi-engine/ui";

/** Sends half of an emoji in a log line, an interface text and a key, and moves in the same step. */
export class HalfCharacter extends Component {
  override onStart(): void {
    const half = "😀".slice(0, 1);
    const line = `Half ${half}`;
    this.log(line);
    this.log("Not half \\ud83d");
    this.ui.add(new Layer({}, [new Text(line)]));
    Environment.set({ sky: { material: "assets/materials/sky.mat", params: { [half]: 0.5 } } });
    this.transform2d.x = 1;
  }
}
