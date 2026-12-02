import { Time } from "phi-engine/game";
import { Component } from "phi-engine/scene";
import { Layer, Row, Text } from "phi-engine/ui";

/** On frame 2, adds a text to its row and then moves the row to a second layer. */
export class MovingRow extends Component {
  private readonly first = new Layer();

  private readonly second = new Layer();

  private readonly row = new Row();

  override onStart(): void {
    this.first.add(this.row);
    this.ui.add(this.first);
    this.ui.add(this.second);
  }

  override onUpdate(_dt: number): void {
    if (Time.frame === 2) {
      this.row.add(new Text("Oil"));
      this.first.remove(this.row);
      this.second.add(this.row);
    }
  }
}
