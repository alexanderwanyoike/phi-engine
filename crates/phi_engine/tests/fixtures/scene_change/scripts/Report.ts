import { Component } from 'phi-engine/scene';
import { lifecycle } from './lifecycle';

/** Puts the onDestroy() count of the scenes before it in x, and their onStart() count in y. */
export class Report extends Component {
  override onStart(): void {
    this.transform2d.x = lifecycle.destroys;
    this.transform2d.y = lifecycle.starts;
  }
}
