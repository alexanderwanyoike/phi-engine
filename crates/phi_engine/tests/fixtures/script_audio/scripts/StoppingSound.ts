import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { report } from './report';

const THEME = 'assets/music/theme.wav';

/** Reports the volume of loops after a volume change during a stop fade of the sound or its bus. */
export class StoppingSound extends Component {
  override onStart(): void {
    const sound = Audio.play(THEME, { volume: 0.8, loop: true });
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

    const fading = Audio.play(THEME, { bus: 'music', volume: 0.8, loop: true });
    Audio.bus('music').stopAll({ fadeSeconds: 2 });
    fading.volume = 0.2;
    fading.fadeTo(0.1, { seconds: 0 });
    const stopped = Audio.play(THEME, { bus: 'effects', loop: true });
    Audio.bus('effects').stopAll();
    report(this, 'bus stopping', {
      fading: { volume: fading.volume, playing: fading.playing },
      stopped: stopped.playing,
    });
  }
}
