import { Component, registerComponents, type EntityBlueprint } from 'phi-engine/scene';

const badChildren: unknown[] = [
  { name: 'bad', mesh3d: { shape: 'cone' } },
  { name: 'bad', viewLayer: 7 },
  { name: 'bad', collider2d: {}, collider3d: {} },
];

class SpawnBadChild extends Component {
  override onStart(): void {
    const count = this.scene.entityCount();
    for (const bad of badChildren) {
      const blueprint = {
        name: 'parent',
        transform3d: {},
        children: [{ name: 'good', transform3d: {} }, bad],
      } as unknown as EntityBlueprint;
      let refused = false;
      try {
        this.scene.spawn(blueprint);
      } catch {
        refused = true;
      }
      if (!refused) throw new Error(`spawn accepted ${JSON.stringify(bad)}`);
      if (this.scene.entityCount() !== count) {
        throw new Error(`spawn left part of the tree after ${JSON.stringify(bad)}`);
      }
    }
    const blueprint = {
      name: 'parent',
      parent: this.entity,
      children: [
        { name: 'good', components: [{ type: SpawnOnProp, props: { marker: 'marker', orphan: 'orphan' } }] },
        { name: 'bad', mesh3d: { shape: 'cone' } },
      ],
    } as unknown as EntityBlueprint;
    const children = this.entity.children.length;
    let refused = false;
    try {
      this.scene.spawn(blueprint);
    } catch {
      refused = true;
    }
    if (!refused) throw new Error('spawn accepted a bad child under a parent');
    if (this.entity.children.length !== children) {
      throw new Error('the parent kept a child of the refused tree');
    }
    if (this.scene.findByName('orphan') !== null) {
      throw new Error('a spawn under the refused tree stayed');
    }
    this.scene.spawn({ name: 'after', transform3d: {} });
  }
}

class SpawnOnProp extends Component {
  set marker(name: string) {
    this.scene.spawn({ name });
  }

  set orphan(name: string) {
    this.scene.spawn({ name, parent: this.scene.findByName('parent') ?? undefined });
  }
}

registerComponents({ SpawnBadChild, SpawnOnProp });
