import { Audio, type PlayingSound } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { report } from './report';

/**
 * Reports the master volume and the buses after a set, in the next update, during a fade and
 * after it. Then stops the effects bus with a fade.
 */
export class BusGetters extends Component {
  private frames = 0;

  private loop: PlayingSound | null = null;

  override onStart(): void {
    const music = Audio.bus('music');
    Audio.volume = 0.9;
    music.volume = 0.5;
    music.muted = true;
    Audio.bus('effects').fadeTo(0.2, { seconds: 0.5 });
    this.loop = Audio.play('assets/music/theme.wav', { bus: 'effects', loop: true });
    report(this, 'set', { ...this.values(), same: Audio.bus('music') === music });
  }

  override onUpdate(): void {
    this.frames += 1;
    if (this.frames === 1) report(this, 'next', this.values());
    if (this.frames === 15) report(this, 'fading', this.values());
    if (this.frames === 40) {
      report(this, 'faded', this.values());
      Audio.bus('effects').stopAll({ fadeSeconds: 0.25 });
      report(this, 'stopping', { playing: this.loop?.playing });
    }
    if (this.frames === 70) report(this, 'stopped', { playing: this.loop?.playing });
  }

  private values(): object {
    const music = Audio.bus('music');
    return {
      volume: Audio.volume,
      music: music.volume,
      muted: music.muted,
      effects: Audio.bus('effects').volume,
    };
  }
}
