import { Component } from 'phi-engine/scene';

export class RetryTree extends Component {
  override onStart(): void {
    this.scene.spawn({
      name: 'parent',
      transform2d: { x: 5 },
      children: [{ name: 'child', transform2d: { x: 2 } }],
    });
    throw new Error('retry before the tree reaches Rust');
  }
}
