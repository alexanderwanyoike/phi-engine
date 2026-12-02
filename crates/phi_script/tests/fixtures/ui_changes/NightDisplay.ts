import { Time } from "phi-engine/game";
import { Color } from "phi-engine/math";
import { Component } from "phi-engine/scene";
import { Bar, Layer, Text } from "phi-engine/ui";

/**
 * On frame 2, changes its text two times and its colour. On frame 3, changes its text and
 * then changes it back. On each frame, sets the bar to the value that it already has.
 */
export class NightDisplay extends Component {
  private night!: Text;

  private oil!: Bar;

  override onStart(): void {
    this.night = new Text("Night 1 of 3");
    this.oil = new Bar({ value: 1 });
    this.ui.add(new Layer({}, [this.night, this.oil]));
  }

  override onUpdate(_dt: number): void {
    if (Time.frame === 2) {
      this.night.text = "Night 2 of 3";
      this.night.text = "Night 3 of 3";
      this.night.color = new Color(1, 0.8, 0.4);
    }
    if (Time.frame === 3) {
      this.night.text = "Dawn";
      this.night.text = "Night 3 of 3";
    }
    this.oil.value = 1;
  }
}
