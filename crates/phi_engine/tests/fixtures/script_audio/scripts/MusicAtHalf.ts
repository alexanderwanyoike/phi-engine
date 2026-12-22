import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';

/** Sets the music bus to half and plays a loop at 0.8 on it. */
export class MusicAtHalf extends Component {
  override onStart(): void {
    Audio.bus('music').volume = 0.5;
    Audio.play('assets/music/theme.wav', { bus: 'music', volume: 0.8, loop: true });
  }
}
