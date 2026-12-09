import { Component, type PrefabPath } from 'phi-engine/scene';

export class RejectPrefab extends Component {
  override onStart(): void {
    const count = this.scene.entityCount();
    try {
      this.scene.spawnPrefab('prefabs/missing.pfb' as PrefabPath);
      throw new Error('the path was accepted');
    } catch (error) {
      if (
        !(error instanceof Error) ||
        !error.message.includes('prefabs/missing.pfb') ||
        !error.message.includes('prefabs/room.pfb') ||
        this.scene.entityCount() !== count
      ) throw error;
      this.transform2d.z = 1;
    }
  }
}
