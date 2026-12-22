import { Audio, type PlayingSound } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { report } from './report';

const THEME = 'assets/music/theme.wav';

function values(sound: PlayingSound): object {
  return { volume: sound.volume, playing: sound.playing, bus: sound.bus };
}

/**
 * Reports a loop after a set and a fade, a loop with a fade-in, and a one-shot of 0.14 s. Then
 * stops the loops, one with a fade.
 */
export class SoundGetters extends Component {
  private frames = 0;

  private readonly loop = Audio.play(THEME, { bus: 'music', volume: 0.8, loop: true });

  private readonly fadeIn = Audio.play(THEME, { loop: true, fadeInSeconds: 0.5 });

  private readonly oneShot = Audio.play(THEME);

  override onStart(): void {
    report(this, 'start', {
      loop: values(this.loop),
      fadeIn: values(this.fadeIn),
      oneShot: values(this.oneShot),
    });
    this.loop.volume = 0.6;
    const set = this.loop.volume;
    this.loop.fadeTo(0.3, { seconds: 0.5 });
    report(this, 'set', { set, fade: this.loop.volume });
  }

  override onUpdate(): void {
    this.frames += 1;
    if (this.frames === 40) {
      report(this, 'faded', {
        loop: values(this.loop),
        fadeIn: values(this.fadeIn),
        oneShot: values(this.oneShot),
      });
      this.fadeIn.stop({ fadeSeconds: 0.25 });
      this.loop.stop();
      report(this, 'stopping', { fadeIn: this.fadeIn.playing, loop: this.loop.playing });
    }
    if (this.frames === 70) report(this, 'stopped', { fadeIn: this.fadeIn.playing });
  }
}
