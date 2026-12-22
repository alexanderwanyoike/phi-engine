import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { report } from './report';

/** Sets the music bus to 0 and fades it back to its last value of 1 in one later step. */
export class BusFadeBack extends Component {
  private frames = 0;

  private readonly seen: number[] = [];

  override onUpdate(): void {
    this.frames += 1;
    const music = Audio.bus('music');
    if (this.frames === 3) {
      music.volume = 0;
      music.fadeTo(1, { seconds: 0.01 });
    }
    this.seen.push(music.volume);
    if (this.frames === 6) report(this, 'seen', this.seen);
  }
}
