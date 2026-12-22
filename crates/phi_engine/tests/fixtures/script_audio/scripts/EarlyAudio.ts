import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { report } from './report';

function errorOf(call: () => unknown): string {
  try {
    call();
  } catch (error) {
    if (error instanceof Error) return `${error.name}: ${error.message}`;
  }
  return 'no error';
}

// This code runs when the module loads, before the first step data.
const early = [
  errorOf(() => Audio.bus('music')),
  errorOf(() => Audio.play('assets/music/theme.wav')),
  errorOf(() => Audio.volume),
  errorOf(() => {
    Audio.volume = 0.5;
  }),
];

/** Reports the errors of Audio calls before the first step. */
export class EarlyAudio extends Component {
  override onStart(): void {
    report(this, 'early', early);
    report(this, 'volume', Audio.volume);
  }
}
