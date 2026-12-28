import { Component, registerComponents } from 'phi-engine/scene';

/** Spawns the prefab with the rig in its first fixed step. */
class RigSpawner extends Component {
  private spawned = false;

  override onFixedUpdate(): void {
    if (this.spawned) return;
    this.spawned = true;
    this.scene.spawnPrefab('prefabs/rig.pfb');
  }
}

registerComponents({ RigSpawner });
