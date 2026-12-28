import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';

/** Punches in the first fixed step. */
export class StepPuncher extends Component {
  private started = false;

  override onFixedUpdate(): void {
    if (this.started) return;
    this.started = true;
    fighterOf(this)?.play('Punch');
  }
}
