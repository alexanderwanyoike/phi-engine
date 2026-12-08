import { Component } from 'phi-engine/scene';
import type { PrefabSpawnOptions } from 'phi-engine/scene';

export class RejectPrefabOptions extends Component {
  override onStart(): void {
    const cases: [PrefabSpawnOptions, string, string][] = [
      [{ transform2d: { x: Number.NaN } }, 'transform2d.x', 'NaN'],
      [{ transform2d: { scaleY: Infinity } }, 'transform2d.scaleY', 'Infinity'],
      [{ transform3d: { z: 1e40 } }, 'transform3d.z', '1e+40'],
    ];
    const count = this.scene.entityCount();
    for (const [options, field, value] of cases) {
      try {
        this.scene.spawnPrefab('prefabs/room.pfb', options);
        throw new Error('invalid options accepted');
      } catch (error) {
        if (!(error instanceof RangeError) || !error.message.includes('spawnPrefab') ||
            !error.message.includes(field) || !error.message.includes(value) ||
            !error.message.includes('such as') || this.scene.entityCount() !== count) throw error;
      }
    }
    const good = this.scene.spawnPrefab('prefabs/room.pfb', { transform3d: { z: 1 } });
    if (good.findChild('leaf')) this.transform2d.z = 1;
  }
}
