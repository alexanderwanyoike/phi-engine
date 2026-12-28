import { Component, type Entity } from 'phi-engine/scene';

import { fighterOf } from './fighter';

/** Plays the clip of its prop at the first trigger enter. */
export class TriggerPlayer extends Component {
  public clip: 'Punch' | 'Idle' = 'Punch';

  override onTriggerEnter(_other: Entity): void {
    fighterOf(this)?.play(this.clip);
  }
}
