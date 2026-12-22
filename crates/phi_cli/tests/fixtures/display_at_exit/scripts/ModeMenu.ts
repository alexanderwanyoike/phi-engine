import { Component } from "phi-engine/scene";
import { Display } from "phi-engine/settings";
import { Button, Layer } from "phi-engine/ui";

/** A button that goes to the smallest mode, and the prompt that keeps the mode. */
export class ModeMenu extends Component {
  private prompt!: Layer;

  override onStart(): void {
    const mode = Display.modes.at(-1);
    const apply = (): void => Display.apply({ windowMode: "fullscreen", mode });
    this.ui.add(new Layer({ anchor: "center" }, [new Button("Apply", apply)]));

    const keep = new Button("Keep", () => Display.confirm());
    this.prompt = this.ui.add(
      new Layer({ anchor: "center", modal: true, visible: false }, [keep]),
    );
  }

  override onUpdate(): void {
    this.prompt.visible = Display.change.state === "waiting";
  }
}
