import { Assets } from 'phi-engine/assets';
import { Body3D, Collider3D } from 'phi-engine/physics';
import { Component, registerComponents, type Entity } from 'phi-engine/scene';

const rig = 'prefabs/rig.pfb';

function hipsOf(enemy: Entity): Entity | null {
  return enemy.findChild('Body')?.findChild('Armature')?.findChild('Hips') ?? null;
}

/**
 * Spawns the prefab with the rig when its assets are ready. It spawns an entity whose name has the
 * part data of Hips that it sees in the same phase. With `change`, it then changes the collider of
 * Hips.
 */
class PartReader extends Component {
  change = false;

  private hips: Entity | null = null;

  override onStart(): void {
    Assets.preload([rig]);
  }

  override onFixedUpdate(): void {
    if (this.hips) {
      if (this.change) {
        const collider = this.hips.get(Collider3D);
        if (collider) collider.density = 5;
      }
      return;
    }
    if (!Assets.isReady(rig)) return;
    this.hips = hipsOf(this.scene.spawnPrefab(rig));
    const report = {
      kind: this.hips?.get(Body3D)?.kind ?? null,
      layers: this.hips?.get(Collider3D)?.layers ?? null,
    };
    this.scene.spawn({ name: JSON.stringify(report) });
  }
}

registerComponents({ PartReader });
