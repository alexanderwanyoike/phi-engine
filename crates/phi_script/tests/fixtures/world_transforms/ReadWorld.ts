import { Component } from 'phi-engine/scene';

export class ReadWorld extends Component {
  override onFixedUpdate(): void {
    this.transform2d.x += 4;
    if (this.entity.worldTransform2d.position.x !== this.transform2d.x) {
      throw new Error('The root world transform did not show the local change.');
    }
    const child = this.entity.findChild('child');
    if (!child) throw new Error('The script needs the child.');
    const host = globalThis as typeof globalThis & { __phiWorldTransform: (id: number) => string };
    const read = host.__phiWorldTransform;
    let calls = 0;
    host.__phiWorldTransform = (id) => {
      calls += 1;
      return read(id);
    };
    try {
      this.transform2d.y = child.worldTransform2d.position.x;
      if (child.worldTransform3d.position.x !== 0 || child.worldTransform2d.position.x !== this.transform2d.y || calls !== 1) {
        throw new Error('Both transforms must use one host call per phase.');
      }
    } finally {
      host.__phiWorldTransform = read;
    }
  }
}
