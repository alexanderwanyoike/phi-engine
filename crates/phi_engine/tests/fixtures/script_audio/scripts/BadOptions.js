import { Audio } from 'phi-engine/audio';
import { Component } from 'phi-engine/scene';
import { report } from './report';

function errorOf(call) {
  try {
    call();
  } catch (error) {
    return `${error.name}: ${error.message}`;
  }
  return 'no error';
}

/** Reports the errors of option values that are not objects, in a game with no type check. */
export class BadOptions extends Component {
  onStart() {
    const music = Audio.bus('music');
    const sound = Audio.play('assets/music/theme.wav', { bus: 'music', loop: true });
    report(this, 'bad options', [
      errorOf(() => sound.stop(1)),
      errorOf(() => sound.stop(null)),
      errorOf(() => music.stopAll(1)),
      errorOf(() => music.fadeTo(0.3, 0.4)),
      errorOf(() => sound.fadeTo(0.3)),
    ]);
    report(this, 'strings', [
      errorOf(() => {
        music.volume = '0.5';
      }),
      errorOf(() => sound.stop('1')),
    ]);
    report(this, 'after bad options', sound.playing);
    report(this, 'no options', errorOf(() => sound.stop(undefined)));
    report(this, 'stopped', sound.playing);
    report(
      this,
      'string mute',
      errorOf(() => {
        music.muted = 'false';
      }),
    );
    report(this, 'null fade', errorOf(() => sound.stop({ fadeSeconds: null })));
  }
}
