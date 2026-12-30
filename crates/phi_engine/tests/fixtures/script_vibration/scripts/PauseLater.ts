import { Game } from 'phi-engine/game';
import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';

/** Plays a long pulse in its first frame and pauses the game in its third frame. */
export class PauseLater extends Component {
  static override runsWhenPaused = true;

  private frames = 0;

  override onUpdate(): void {
    this.frames += 1;
    if (this.frames === 1) Input.vibrate({ strength: 0.5, seconds: 3 });
    if (this.frames === 3) Game.pause();
  }
}
