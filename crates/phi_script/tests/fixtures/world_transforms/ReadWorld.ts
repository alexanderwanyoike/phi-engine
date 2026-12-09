import { Component } from 'phi-engine/scene';

export class ReadWorld extends Component {
  override onFixedUpdate(): void {
    this.transform2d.x += 4;
    if (this.entity.worldTransform2d.position.x !== this.transform2d.x) {
      throw new Error('The root world transform did not show the local change.');
    }
    const child = this.entity.findChild('child');
    if (!child) throw new Error('The script needs the child.');
    this.transform2d.y = child.worldTransform2d.position.x;
  }
}
