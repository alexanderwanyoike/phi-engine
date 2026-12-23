import { Color } from "phi-engine/math";
import { Component } from "phi-engine/scene";
import { Settings } from "phi-engine/settings";
import { Layer, Text } from "phi-engine/ui";

/**
 * Makes a layer with an order that is not whole, or a text with a colour that is not a number,
 * or sets a text scale that is too large.
 */
export class WrongValue extends Component {
  value = "";

  override onStart(): void {
    if (this.value === "order") {
      this.ui.add(new Layer({ order: 0.5 }));
    } else if (this.value === "text_scale") {
      Settings.textScale = 3;
    } else {
      this.ui.add(new Layer({}, [new Text("Oil", { color: new Color(Number.NaN, 0, 0) })]));
    }
  }
}
