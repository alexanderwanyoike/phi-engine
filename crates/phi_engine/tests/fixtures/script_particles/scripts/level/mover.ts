import { Component } from 'phi-engine/scene';

/** Moves two units along x in each update. */
export class Mover extends Component {
  override onUpdate(): void {
    this.entity.transform3d.x += 2;
  }
}
