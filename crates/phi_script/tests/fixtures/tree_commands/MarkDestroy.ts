import { Component } from 'phi-engine/scene';

export class MarkDestroy extends Component {
  override onDestroy(): void {
    const counter = this.scene.findByName('counter');
    if (counter) counter.transform2d.x = counter.transform2d.x * 10 + this.transform2d.x;
  }
}
