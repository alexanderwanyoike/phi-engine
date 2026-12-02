import { Color } from "phi-engine/math";
import { Component } from "phi-engine/scene";
import { Bar, Column, Icon, Layer, Row, Text, Theme } from "phi-engine/ui";

const OIL = new Color(0.85, 0.54, 0.31);

/** A small HUD: the night, an oil bar that is half full, and three lamps. */
export class HudDisplay extends Component {
  private oil!: Bar;

  override onStart(): void {
    const panel = new Column({ gap: 12, padding: 16, background: Theme.panel });
    panel.add(new Text("Night 2 of 3", { size: "heading" }));
    panel.add(new Text("Oil"));
    this.oil = panel.add(new Bar({ value: 1, width: 400, height: 24, fill: OIL }));
    panel.add(new Row({}, [new Icon("circle"), new Icon("circle"), new Icon("circle")]));
    this.ui.add(new Layer({ anchor: "top-left" }, [panel]));
  }

  override onUpdate(_dt: number): void {
    this.oil.value = 0.5;
  }
}
