import { Assets } from 'phi-engine/assets';
import { Component, Mesh3D, registerComponents, type PrefabPath } from 'phi-engine/scene';

const room = 'prefabs/model-room.pfb';

export class SpawnModelPrefab extends Component {
  override onStart(): void {
    if (!Assets.isReady(room)) throw new Error('The prefab must be ready');
    for (const invalid of ['assets/models/assembly.gltf', null]) {
      try {
        this.scene.spawnPrefab(invalid as unknown as PrefabPath);
        throw new Error('An invalid value cannot name a prefab');
      } catch (error) {
        if (!(error instanceof Error) || !error.message.includes(`the project has no prefab file ${String(invalid)}`)) {
          throw error;
        }
      }
    }
    const copy = this.scene.spawnPrefab(room, { name: 'copy', parent: this.entity });
    const model = copy.findChild('model');
    const body = model?.findChild('Body');
    const arm = body?.findChild('Arm');
    const first = arm?.findChild('Arm.primitive0');
    const second = arm?.findChild('Arm.primitive1');
    if (
      !model || !body || !arm || !first || !second ||
      body.transform3d.x !== 2 ||
      first.get(Mesh3D)?.mesh !== 'assets/models/assembly.gltf#Mesh0/Primitive0' ||
      second.get(Mesh3D)?.mesh !== 'assets/models/assembly.gltf#Mesh0/Primitive1' ||
      first.get(Mesh3D)?.alphaMode !== 'mask' ||
      first.get(Mesh3D)?.alphaCutoff !== 0.25 ||
      copy.findChild('after')?.parent !== copy
    ) {
      throw new Error('The model tree is incomplete');
    }
    first.transform3d.x = 4;
    this.transform2d.z = 1;
  }
}

class PreloadModelPrefab extends SpawnModelPrefab {
  static override runsWhenPaused = true;

  private spawned = false;

  override onStart(): void {
    if (Assets.isReady(room)) throw new Error('The prefab is not requested yet');
    try {
      this.scene.spawnPrefab(room);
      throw new Error('The prefab spawned before its model was ready');
    } catch (error) {
      if (!(error instanceof Error) || !error.message.includes("Assets.preload(['prefabs/model-room.pfb'])")) {
        throw error;
      }
    }
    Assets.preload([room]);
    if (Assets.isReady(room)) throw new Error('The preload changed the current step');
  }

  override onUpdate(): void {
    if (!this.spawned && Assets.isReady(room)) {
      super.onStart();
      this.spawned = true;
    }
  }
}

class ReloadedModelPrefab extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates !== 2) return;
    const copy = this.scene.spawnPrefab(room, { name: 'reloaded' });
    if (!copy.findChild('Tail')) throw new Error('The prefab library missed the new model node');
    this.transform2d.z = 1;
  }
}

registerComponents({ SpawnModelPrefab, PreloadModelPrefab, ReloadedModelPrefab });
