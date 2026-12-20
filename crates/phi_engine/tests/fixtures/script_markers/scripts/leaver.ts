import { Component } from 'phi-engine/scene';

/** Destroys its entity in the fifth fixed step. */
export class Leaver extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    if (this.steps === 5) this.entity.destroy();
  }
}
