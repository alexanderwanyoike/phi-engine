import { Color } from "phi-engine/math";
import { Component } from "phi-engine/scene";
import { Layer, Text } from "phi-engine/ui";

/** Makes a layer with an order that is not whole, or a text with a colour that is not a number. */
export class WrongValue extends Component {
  value = "";

  override onStart(): void {
    if (this.value === "order") {
      this.ui.add(new Layer({ order: 0.5 }));
    } else {
      this.ui.add(new Layer({}, [new Text("Oil", { color: new Color(Number.NaN, 0, 0) })]));
    }
  }
}
