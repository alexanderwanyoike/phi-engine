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

/** A component of a JavaScript game, which has no type check of the bus names. */
export class UnknownBus extends Component {
  onStart() {
    report(this, 'unknown bus', errorOf(() => Audio.bus('musik')));
    report(this, 'unknown play', errorOf(() => Audio.play('assets/music/theme.wav', { bus: 'sfx' })));
  }
}
