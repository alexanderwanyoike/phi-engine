import { Game } from "phi-engine/game";
import { SaveFile } from "phi-engine/save";
import { Component } from "phi-engine/scene";

interface Progress {
  frame: number;
  filler: string;
}

const ProgressFile = SaveFile.define<Progress>("progress", {
  version: 1,
  defaults: { frame: 0, filler: "" },
});

const SLOTS = ["a", "b", "c", "d", "e", "f"];

/** A write of this size does not end before the process does. */
const FILLER = "x".repeat(500_000);

/** Saves the number of the frame in each slot in each frame, and quits at a frame. */
export class SaveEachFrame extends Component {
  /** 0 is never. */
  quitFrame = 0;

  private frame = ProgressFile.slot("a").load().frame;

  override onUpdate(): void {
    this.frame += 1;
    for (const slot of SLOTS) {
      ProgressFile.slot(slot).save({ frame: this.frame, filler: FILLER });
    }
    if (this.frame === this.quitFrame) Game.quit();
  }
}
