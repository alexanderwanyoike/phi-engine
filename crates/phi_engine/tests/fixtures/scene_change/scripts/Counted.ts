import { Component } from 'phi-engine/scene';
import { destroyCounts } from './lifecycle';

/** Counts its onDestroy() calls. */
export class Counted extends Component {
  override onStart(): void {
    destroyCounts.set(this, 0);
  }

  override onDestroy(): void {
    destroyCounts.set(this, (destroyCounts.get(this) ?? 0) + 1);
  }
}
