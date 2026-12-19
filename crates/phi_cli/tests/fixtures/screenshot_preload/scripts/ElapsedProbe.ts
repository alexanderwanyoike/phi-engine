import { Assets } from "phi-engine/assets";
import { Time } from "phi-engine/game";
import { Component } from "phi-engine/scene";

/**
 * Preloads a large image at the start, and fails the run when frame 10 has not run the game
 * time of the frames after the preload.
 */
export class ElapsedProbe extends Component {
  static override runsWhenPaused = true;

  override onStart(): void {
    Assets.preload(["assets/images/large.png"]);
  }

  override onUpdate(): void {
    if (Time.frame === 10 && Time.elapsed < 8 / 60) {
      throw new Error(`frame 10 ran only ${Time.elapsed} s of game time`);
    }
  }
}
