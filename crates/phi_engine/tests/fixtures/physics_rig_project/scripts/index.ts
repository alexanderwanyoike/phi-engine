import { Assets } from 'phi-engine/assets';
import { Component, registerComponents } from 'phi-engine/scene';

const rig = 'prefabs/rig.pfb';

/** Spawns the prefab with the rig when its assets are ready. */
class RigSpawner extends Component {
  private spawned = false;

  override onStart(): void {
    Assets.preload([rig]);
  }

  override onFixedUpdate(): void {
    if (this.spawned || !Assets.isReady(rig)) return;
    this.spawned = true;
    this.scene.spawnPrefab(rig);
  }
}

registerComponents({ RigSpawner });
