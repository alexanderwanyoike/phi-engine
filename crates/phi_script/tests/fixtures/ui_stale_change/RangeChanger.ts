import { Input, Press } from "phi-engine/input";
import { Component } from "phi-engine/scene";
import { Choice, Column, Layer, Slider } from "phi-engine/ui";

/**
 * A slider from 0 to 100 at 90 and a choice of three options at the second. While right is
 * held, a fixed update makes the slider end at 95 and the choice have two options, after
 * Rust made the change event from the old values. Puts the value in x and the selection in y.
 */
export class RangeChanger extends Component {
  private slider!: Slider;

  private choice!: Choice;

  override onStart(): void {
    this.slider = new Slider("Volume", () => {}, { min: 0, max: 100, step: 10, value: 90 });
    this.choice = new Choice("Size", ["a", "b", "c"], () => {}, { selected: 1 });
    this.ui.add(new Layer({ modal: true }, [new Column({}, [this.slider, this.choice])]));
  }

  override onFixedUpdate(_dt: number): void {
    if (Input.action("ui_right", Press.IsDown)) {
      this.slider.max = 95;
      this.choice.options = ["a", "b"];
    }
  }

  override onUpdate(_dt: number): void {
    this.transform2d.x = this.slider.value;
    this.transform2d.y = this.choice.selected;
  }
}
