import { CharacterBody3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/** Plays Idle at the contact, and reports the error of a move in the callback. */
export class Combo extends Component {
  override onStart(): void {
    const fighter = fighterOf(this);
    fighter?.play('Punch');
    fighter?.onMarker('contact', () => {
      fighter.play('Idle');
      try {
        this.get(CharacterBody3D)?.moveAndSlide();
        report(this, { moved: true });
      } catch (error) {
        report(this, { error: (error as Error).message });
      }
    });
  }
}
