import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { report } from './report';

const THEME = 'assets/music/theme.wav';

/** The kind and the text of the error of a call. */
function errorOf(call: () => void): string {
  try {
    call();
  } catch (error) {
    if (error instanceof Error) return `${error.name}: ${error.message}`;
  }
  return 'no error';
}

/** Reports the errors of bad volumes, times and values of the audio calls. */
export class AudioMessages extends Component {
  override onStart(): void {
    const music = Audio.bus('music');
    const sound = Audio.play(THEME, { loop: true });
    const options: unknown = { seconds: 1 };
    report(this, 'messages', [
      errorOf(() => {
        music.volume = -0.5;
      }),
      errorOf(() => music.fadeTo(0.3, { seconds: -1 })),
      errorOf(() => {
        Audio.volume = Number.NaN;
      }),
      errorOf(() => sound.stop({ fadeSeconds: Number.POSITIVE_INFINITY })),
      errorOf(() => music.fadeTo(-1, options as { seconds: number })),
      errorOf(() => music.stopAll({ fadeSeconds: -1 })),
      errorOf(() => {
        sound.volume = -1;
      }),
      errorOf(() => sound.fadeTo(0.5, { seconds: Number.NaN })),
      errorOf(() => Audio.play(THEME, { fadeInSeconds: -1 })),
      errorOf(() => {
        music.volume = 1e100;
      }),
      errorOf(() => {
        (music as { muted: unknown }).muted = 'yes';
      }),
    ]);
  }
}
