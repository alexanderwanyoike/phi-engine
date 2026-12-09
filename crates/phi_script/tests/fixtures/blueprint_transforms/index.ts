import { Vector2, Vector3 } from 'phi-engine/math';
import { Component, registerComponents, Transform2D, Transform3D, type EntityBlueprint, type PrefabSpawnOptions } from 'phi-engine/scene';

class PlaceEntities extends Component {
  public probeWorldScale = false;

  override onStart(): void {
    const three = this.scene.spawn({
      name: 'three',
      transform3d: { position: new Vector3(3, 4, 5), scale: new Vector3(2, 2, 2) },
      mesh3d: { shape: 'cube' },
      collider3d: {},
    });
    if (three.transform3d.x !== 3 || three.transform3d.y !== 4 || three.transform3d.z !== 5 ||
      three.transform3d.scaleX !== 2 || three.transform3d.scaleY !== 2 || three.transform3d.scaleZ !== 2) {
      throw new Error('The 3D blueprint ignored its position or scale.');
    }

    const two = this.scene.spawn({
      name: 'two',
      transform2d: { position: new Vector2(6, 7), scale: new Vector2(2, 3) },
      sprite2d: {},
      collider2d: {},
    });
    if (two.transform2d.x !== 6 || two.transform2d.y !== 7 || two.transform2d.scaleX !== 2 || two.transform2d.scaleY !== 3) {
      throw new Error('The 2D blueprint ignored its position or scale.');
    }

    const prefab = this.scene.spawnPrefab('prefabs/room.pfb', {
      name: 'copy',
      transform3d: { position: new Vector3(8, 9, 10), scale: new Vector3(4, 5, 6) },
    });
    if (prefab.transform3d.x !== 8 || prefab.transform3d.y !== 9 || prefab.transform3d.z !== 10 ||
      prefab.transform3d.scaleX !== 4 || prefab.transform3d.scaleY !== 5 || prefab.transform3d.scaleZ !== 6) {
      throw new Error('The prefab ignored its position or scale.');
    }

    const options3d = new class {
      get position(): Vector3 { return new Vector3(10, 11, 12); }
      get scale(): Vector3 { return new Vector3(3, 4, 5); }
    }();
    const options2d = new class {
      get position(): Vector2 { return new Vector2(13, 14); }
      get scale(): Vector2 { return new Vector2(6, 7); }
    }();
    const fromGetters = new Transform3D(options3d);
    const fromInstance = new Transform3D(fromGetters);
    const twoFromGetters = new Transform2D(options2d);
    if (fromInstance.x !== 10 || fromInstance.y !== 11 || fromInstance.z !== 12 ||
      fromInstance.scaleX !== 3 || fromInstance.scaleY !== 4 || fromInstance.scaleZ !== 5 ||
      twoFromGetters.x !== 13 || twoFromGetters.y !== 14 || twoFromGetters.scaleX !== 6 || twoFromGetters.scaleY !== 7) {
      throw new Error('The transform constructor ignored a declared accessor or existing transform.');
    }
    this.scene.spawn({ name: 'provided', transform3d: options3d });

    if (this.probeWorldScale) {
      this.scene.spawn({ name: 'three-scale', parent: three, transform3d: {} });
      this.scene.spawn({ name: 'copy-scale', parent: prefab, transform3d: {} });
      this.scene.spawn({ name: 'two-scale', parent: two, transform2d: { x: 1, y: 1 } });
    }

    const mixed = { position: new Vector3(3, 4, 5), x: 9 };
    for (const call of [
      () => this.scene.spawn({ transform3d: mixed } as unknown as EntityBlueprint),
      () => this.scene.spawnPrefab('prefabs/room.pfb', { transform3d: mixed } as unknown as PrefabSpawnOptions),
    ]) {
      let rejected = false;
      try {
        call();
      } catch (error) {
        if (!(error instanceof Error) || !error.message.includes('position') || !error.message.includes('x')) throw error;
        rejected = true;
      }
      if (!rejected) throw new Error('A mixed position was accepted.');
    }
  }
}

registerComponents({ PlaceEntities });
