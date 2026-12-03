import { Component } from 'phi-engine/scene';

/** Throws in onDestroy() when `throws` is true. */
export class Thrower extends Component {
  throws = false;

  override onDestroy(): void {
    if (this.throws) throw new Error('Thrower onDestroy failed');
  }
}
