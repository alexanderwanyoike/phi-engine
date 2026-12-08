import { Component } from 'phi-engine/scene';
import { MarkDestroy } from './MarkDestroy';

export class BuildTree extends Component {
  override onStart(): void {
    this.entity.name = 'counter';
    this.scene.spawn({
      name: 'first',
      transform2d: { x: 5 },
      transform3d: { x: 5 },
      children: [{ name: 'child', transform2d: { x: 2 }, transform3d: { x: 2 } }],
    });
    this.scene.spawn({ name: 'second', transform2d: { x: 20 }, transform3d: { x: 20 } });
    const doomed = this.scene.spawn({
      transform2d: { x: 3 },
      components: [{ type: MarkDestroy }],
      children: [
        {
          transform2d: { x: 2 },
          components: [{ type: MarkDestroy }],
          children: [{ transform2d: { x: 1 }, components: [{ type: MarkDestroy }] }],
        },
      ],
    });
    doomed.destroy();
    if (doomed.children.length || doomed.isAlive || this.transform2d.x !== 123) {
      throw new Error('tree destruction must run descendant hooks before the parent');
    }
  }

  override onUpdate(): void {
    const first = this.scene.findByName('first');
    const second = this.scene.findByName('second');
    const child = this.scene.findByName('child');
    if (!first || !second || !child) throw new Error('missing tree');
    if (child.parent === first) {
      if (first.findChild('child') !== child) throw new Error('missing child link');
      child.setParent(second);
      if (child.parent !== second || second.children[0] !== child || first.children.length) {
        throw new Error('setParent did not update the script tree immediately');
      }
      try {
        second.setParent(child);
        throw new Error('cycle accepted');
      } catch (error) {
        if (!(error instanceof Error) || !error.message.includes('cannot be its parent'))
          throw error;
      }
    } else if (child.parent === second) {
      if (
        Math.abs(child.transform2d.x + 13) > 0.0001 ||
        Math.abs(child.worldTransform2d.position.x - 7) > 0.0001 ||
        Math.abs(child.transform3d.x + 13) > 0.0001 ||
        Math.abs(child.worldTransform3d.position.x - 7) > 0.0001
      ) {
        throw new Error('keep-world transform was not acknowledged');
      }
      child.setParent(null, { keepWorldTransform: false });
    } else if (Math.abs(child.worldTransform2d.position.x + 13) > 0.0001) {
      throw new Error('keep-local transform did not become the world transform');
    }
  }
}
