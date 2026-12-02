import { Component } from "phi-engine/scene";
import { Layer, Spacer } from "phi-engine/ui";

/** Makes one element more than the limit of 4,096, and then moves its entity to x = 1. */
export class TooManyElements extends Component {
  override onStart(): void {
    const layer = new Layer();
    for (let i = 0; i < 4096; i += 1) {
      layer.add(new Spacer({ size: 1 }));
    }
    this.ui.add(layer);
    this.transform2d.x = 1;
  }
}
