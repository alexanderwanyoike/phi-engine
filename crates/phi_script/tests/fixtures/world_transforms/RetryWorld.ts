import { Component } from 'phi-engine/scene';

export class RetryWorld extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    const x = this.scene.findByName('child')?.worldTransform2d.position.x;
    if (this.updates === 2 && x === 11) throw new Error('retry world snapshot');
    if (this.updates === 3 && x === 7 && this.transform2d) this.transform2d.z = 1;
  }
}
