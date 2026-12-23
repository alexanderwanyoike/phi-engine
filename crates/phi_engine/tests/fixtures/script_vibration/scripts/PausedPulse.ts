import { Game } from 'phi-engine/game';
import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';

/** Pauses the game, and then plays a pulse during the pause, as a pause menu does. */
export class PausedPulse extends Component {
  static override runsWhenPaused = true;

  private frames = 0;

  override onUpdate(): void {
    this.frames += 1;
    if (this.frames === 1) Game.pause();
    if (this.frames === 3) Input.vibrate({ strength: 0.6, seconds: 2 });
  }
}
