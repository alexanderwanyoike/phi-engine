import { Component } from "phi-engine/scene";
import { Settings } from "phi-engine/settings";
import { Choice, Column, Layer, Slider, Toggle } from "phi-engine/ui";

const TEXT_SCALES = [1, 1.5, 2];

/**
 * A modal settings menu. Puts the volume in x, 1 in y while the sound is on, the selected
 * text size in rotation and the text scale in z.
 */
export class SettingsMenu extends Component {
  private volume = 0;

  private sound = false;

  private textSize = 0;

  override onStart(): void {
    const sound = new Toggle("Sound", (on) => {
      this.sound = on;
    });
    const volume = new Slider(
      "Volume",
      (value) => {
        this.volume = value;
      },
      { min: 0, max: 100, step: 10, value: 50 },
    );
    const textSize = new Choice("Text size", ["100%", "150%", "200%"], (selected) => {
      this.textSize = selected;
      Settings.textScale = TEXT_SCALES[selected] ?? 1;
    });
    this.volume = volume.value;
    this.ui.add(
      new Layer({ modal: true }, [new Column({ align: "stretch" }, [sound, volume, textSize])]),
    );
  }

  override onUpdate(_dt: number): void {
    this.transform2d.x = this.volume;
    this.transform2d.y = this.sound ? 1 : 0;
    this.transform2d.rotation = this.textSize;
    this.transform2d.z = Settings.textScale;
  }
}
