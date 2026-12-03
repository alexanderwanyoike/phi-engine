import { Component } from 'phi-engine/scene';
import { lifecycle } from './lifecycle';

/** Counts its onStart() and onDestroy() calls. */
export class Counted extends Component {
  override onStart(): void {
    lifecycle.starts += 1;
  }

  override onDestroy(): void {
    lifecycle.destroys += 1;
  }
}
