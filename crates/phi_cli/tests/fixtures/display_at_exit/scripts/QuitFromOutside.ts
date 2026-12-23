import { Game } from "phi-engine/game";
import { Component } from "phi-engine/scene";
import { Settings } from "phi-engine/settings";

/** With the frame limit of 20, a game with a window needs 100 seconds for these frames. */
const QUIT_FRAME = 2000;

/** Quits in a frame after a tool sets the text scale, or in a step of a tool with many frames. */
export class QuitFromOutside extends Component {
  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    if (Settings.textScale > 1 || this.frame === QUIT_FRAME) Game.quit();
  }
}
