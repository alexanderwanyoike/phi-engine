import { Component } from "phi-engine/scene";
import { Display, Settings } from "phi-engine/settings";
import { Button, Choice, Column, Layer, Text } from "phi-engine/ui";

/** The display menu of docs/SCRIPTING.md. */
export class DocsDisplayMenu extends Component {
  static runsWhenPaused = true;

  private window!: Choice;

  private menu!: Layer;

  private prompt!: Layer;

  private countdown!: Text;

  override onStart(): void {
    const { supports, modes } = Display;
    this.window = new Choice("Window", supports.windowModes, (i) =>
      Display.apply({ windowMode: supports.windowModes[i] }),
    );
    const column = new Column({ gap: 12 }, [this.window]);
    if (supports.modes) {
      const labels = modes.map((m) => `${m.width} x ${m.height} at ${m.refreshRate} Hz`);
      column.add(
        new Choice("Fullscreen resolution", labels, (i) => Display.apply({ mode: modes[i] })),
      );
    }
    this.menu = this.ui.add(new Layer({ anchor: "center" }, [column]));

    this.countdown = new Text("");
    this.prompt = this.ui.add(
      new Layer({ anchor: "center", modal: true, visible: false }, [
        this.countdown,
        new Button("Keep", () => {
          Display.confirm();
          Settings.save();
        }),
        new Button("Revert", () => Display.revert()),
      ]),
    );
  }

  override onUpdate(): void {
    const { change, current, supports } = Display;
    // The window can also change after a revert, or from the system.
    this.window.selected = Math.max(0, supports.windowModes.indexOf(current.windowMode));
    this.menu.visible = change.state !== "waiting";
    this.prompt.visible = change.state === "waiting";
    if (change.state === "waiting") {
      this.countdown.text = `Keep these settings? Revert in ${Math.ceil(change.secondsLeft)} s`;
    }
  }
}
