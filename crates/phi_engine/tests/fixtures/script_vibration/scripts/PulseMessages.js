import { Input } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';
import { report } from './report';

/** The kind and the text of the error of a call. */
function errorOf(call) {
  try {
    call();
  } catch (error) {
    if (error instanceof Error) return `${error.name}: ${error.message}`;
  }
  return 'no error';
}

/** Reports the errors of wrong pulses. Plain JavaScript can give any value. */
export class PulseMessages extends Component {
  onStart() {
    report(this, 'messages', [
      errorOf(() => Input.vibrate(null)),
      errorOf(() => Input.vibrate({ strength: 1.5, seconds: 0.2 })),
      errorOf(() => Input.vibrate({ strength: 0.5, seconds: 9 })),
      errorOf(() => Input.vibrate({ strength: 0.5, seconds: 0 })),
      errorOf(() => Input.vibrate({ strength: Number.NaN, seconds: 0.2 })),
      errorOf(() => Input.vibrate({ seconds: 0.2 })),
      errorOf(() => Input.vibrate({ strength: 0.5 })),
      errorOf(() => Input.vibrate({ low: -0.1, high: 0.5, seconds: 0.2 })),
      errorOf(() => Input.vibrate({ low: 0.5, high: 2, seconds: 0.2 })),
      errorOf(() => Input.vibrate({ low: 0.5, high: 0.5, seconds: Number.POSITIVE_INFINITY })),
      errorOf(() => Input.vibrate({ strength: 0.5, low: 1, seconds: 0.2 })),
      errorOf(() => Input.vibrate({ strength: 0.5, seconds: 1e-60 })),
    ]);
  }
}
