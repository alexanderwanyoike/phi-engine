import { Assets } from 'phi-engine/assets';
import { Component, registerComponents } from 'phi-engine/scene';

const room = 'prefabs/model-room.pfb';

export class SpawnModelPrefab extends Component {
  override onStart(): void {
    if (!Assets.isReady(room)) throw new Error('The prefab must be ready');
    const copy = this.scene.spawnPrefab(room, { name: 'copy', parent: this.entity });
    const model = copy.findChild('model');
    const body = model?.findChild('Body');
    const arm = body?.findChild('Arm');
    const first = arm?.findChild('Arm.primitive0');
    const second = arm?.findChild('Arm.primitive1');
    if (
      !model || !body || !arm || !first || !second ||
      body.transform3d.x !== 2 ||
      first.mesh3d?.mesh !== 'assets/models/assembly.gltf#Mesh0/Primitive0' ||
      second.mesh3d?.mesh !== 'assets/models/assembly.gltf#Mesh0/Primitive1' ||
      first.mesh3d?.alphaMode !== 'mask' ||
      first.mesh3d?.alphaCutoff !== 0.25 ||
      copy.findChild('after')?.parent !== copy
    ) {
      throw new Error('The model tree is incomplete');
    }
    first.transform3d.x = 4;
    this.transform2d.z = 1;
  }
}

registerComponents({ SpawnModelPrefab });
