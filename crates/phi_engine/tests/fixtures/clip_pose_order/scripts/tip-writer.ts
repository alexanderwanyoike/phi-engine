import { Component, type Entity } from 'phi-engine/scene';

import { tipOf } from './fighter';

/** Moves the tip bone to X 5 in each fixed step or at the first trigger enter. */
export class TipWriter extends Component {
  public inFixedUpdate = false;

  override onFixedUpdate(): void {
    if (this.inFixedUpdate) this.write();
  }

  override onTriggerEnter(_other: Entity): void {
    if (!this.inFixedUpdate) this.write();
  }

  private write(): void {
    const tip = tipOf(this);
    if (tip) tip.transform3d.x = 5;
  }
}
