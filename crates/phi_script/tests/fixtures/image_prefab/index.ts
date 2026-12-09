import { Assets } from 'phi-engine/assets';
import { Component, registerComponents, Sprite2D } from 'phi-engine/scene';

const path = 'prefabs/image.pfb';

class SpawnImagePrefab extends Component {
  static override runsWhenPaused = true;

  private spawned = false;

  override onStart(): void {
    try {
      this.scene.spawnPrefab(path);
      throw new Error('The prefab spawned before its image was ready.');
    } catch (error) {
      if (!(error instanceof Error) || !error.message.includes("Assets.preload(['prefabs/image.pfb'])")) {
        throw error;
      }
    }
    Assets.preload([path]);
  }

  override onUpdate(): void {
    if (!this.spawned && Assets.isReady(path)) {
      const copy = this.scene.spawnPrefab(path, { name: 'copy' });
      if (copy.get(Sprite2D)?.image !== 'assets/images/sheet.png') {
        throw new Error('The sprite image is missing.');
      }
      this.spawned = true;
    }
  }
}

registerComponents({ SpawnImagePrefab });
