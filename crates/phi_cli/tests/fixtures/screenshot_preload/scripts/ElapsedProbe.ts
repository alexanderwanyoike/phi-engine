import { Assets } from "phi-engine/assets";
import { Time } from "phi-engine/game";
import { Component } from "phi-engine/scene";

/**
 * Preloads a large image at the start, and fails the run when frame 10 has not run exactly
 * 10 frames of game time.
 */
export class ElapsedProbe extends Component {
  static override runsWhenPaused = true;

  override onStart(): void {
    Assets.preload(["assets/images/large.png"]);
  }

  override onUpdate(): void {
    if (Time.frame === 10 && Math.abs(Time.elapsed - 10 / 60) > 1e-6) {
      throw new Error(`frame 10 ran ${Time.elapsed} s of game time, not 10/60 s`);
    }
  }
}
