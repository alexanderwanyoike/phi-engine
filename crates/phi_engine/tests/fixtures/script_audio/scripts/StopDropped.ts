import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { report } from './report';

/** Stops a loop with a fade in a step that fails, so Rust drops the stop. */
export class StopDropped extends Component {
  private frames = 0;

  private readonly loop = Audio.play('assets/music/theme.wav', { volume: 0.8, loop: true });

  override onUpdate(): void {
    this.frames += 1;
    if (this.frames === 5) {
      this.loop.stop({ fadeSeconds: 2 });
      throw new Error('This step fails, so Rust drops the stop.');
    }
    if (this.frames === 7) {
      this.loop.volume = 0.3;
      report(this, 'after a dropped stop', {
        volume: this.loop.volume,
        playing: this.loop.playing,
      });
    }
  }
}
