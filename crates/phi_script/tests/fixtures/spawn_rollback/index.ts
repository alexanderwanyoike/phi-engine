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
    this.scene.spawn({ name: 'after', transform3d: {} });
  }
}

registerComponents({ SpawnBadChild });
