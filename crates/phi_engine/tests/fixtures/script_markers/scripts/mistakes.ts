import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

function errorOf(call: () => void): string {
  try {
    call();
  } catch (error) {
    return (error as Error).message;
  }
  return 'no error';
}

/** Reports the error of each wrong onMarker call. */
export class Mistakes extends Component {
  override onStart(): void {
    const fighter = fighterOf(this);
    if (!fighter) throw new Error('The fighter has no body.');
    report(this, {
      empty: errorOf(() => fighter.onMarker('', () => {})),
      near: errorOf(() => fighter.onMarker('contakt', () => {})),
      far: errorOf(() => fighter.onMarker('block', () => {})),
    });
    this.entity.findChild('Body')?.destroy();
    report(this, { dead: errorOf(() => fighter.onMarker('contact', () => {})) });
  }
}
