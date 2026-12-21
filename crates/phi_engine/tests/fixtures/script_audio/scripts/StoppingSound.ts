import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { report } from './report';

/** Reports the volume of a loop after a volume change during its stop fade. */
export class StoppingSound extends Component {
  override onStart(): void {
    const sound = Audio.play('assets/music/theme.wav', { volume: 0.8, loop: true });
    sound.stop({ fadeSeconds: 2 });
    sound.volume = 0.2;
    const set = sound.volume;
    sound.fadeTo(0.1, { seconds: 0 });
    let error = 'no error';
    try {
      sound.volume = -1;
    } catch (caught) {
      if (caught instanceof RangeError) error = caught.message;
    }
    report(this, 'stopping', { set, faded: sound.volume, playing: sound.playing, error });
  }
}
