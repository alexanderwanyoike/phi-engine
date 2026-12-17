import type { MeshPath } from 'phi-engine/assets';
import { Component, Mesh3D, registerComponents } from 'phi-engine/scene';
import type { AlphaMode, EntityBlueprint, Mesh3DOptions, MeshShape3D } from 'phi-engine/scene';

function rejects(call: () => void, words: readonly string[]): void {
  try {
    call();
  } catch (error) {
    if (error instanceof Error && words.every((word) => error.message.includes(word))) return;
    throw error;
  }
  throw new Error(`Mesh3D accepted a value that needs ${words.join(', ')}`);
}

const badMeshes = [
  'assets/models/hero.glb',
  'assets/models/hero.glb#Scene0',
  'assets/models/hero.png#Mesh0/Primitive0',
  'assets/models/hero.glb#Mesh01/Primitive0',
  'assets/models/hero.glb#Mesh4294967296/Primitive0',
  '../hero.glb#Mesh0/Primitive0',
  42,
];

export class MeshValueErrors extends Component {
  override onStart(): void {
    const mesh = new Mesh3D();
    for (const shape of ['cone', '', null]) {
      const value = shape as MeshShape3D;
      rejects(() => { mesh.shape = value; }, ['Mesh3D.shape', 'cube']);
      rejects(() => new Mesh3D({ shape: value }), ['Mesh3D.shape', 'cube']);
    }
    for (const path of badMeshes) {
      const value = path as MeshPath;
      rejects(() => { mesh.mesh = value; }, ['Mesh3D.mesh', 'assets/models/hero.glb#Mesh0/Primitive0']);
      rejects(() => new Mesh3D({ mesh: value }), ['Mesh3D.mesh']);
    }
    for (const mode of ['transparent', null]) {
      const value = mode as AlphaMode;
      rejects(() => { mesh.alphaMode = value; }, ['Mesh3D.alphaMode', 'opaque']);
      rejects(() => new Mesh3D({ alphaMode: value }), ['Mesh3D.alphaMode']);
    }
    const both = { shape: 'cube', mesh: 'assets/models/hero.glb#Mesh0/Primitive0' } as unknown as Mesh3DOptions;
    rejects(() => new Mesh3D(both), ['Mesh3D', 'shape', 'mesh', "{ mesh: 'assets/models/hero.glb#Mesh0/Primitive0' }"]);
    const misspelt = { shpae: 'sphere' } as unknown as Mesh3DOptions;
    rejects(() => new Mesh3D(misspelt), ['Mesh3D', 'shpae', "Did you mean 'shape'"]);
    const strange = { glow: 2 } as unknown as Mesh3DOptions;
    rejects(() => new Mesh3D(strange), ['Mesh3D', 'glow', "{ shape: 'sphere' }"]);
    for (const options of ['x', 7, null, []]) {
      const value = options as unknown as Mesh3DOptions;
      rejects(() => new Mesh3D(value), ['Mesh3D needs options', "{ shape: 'sphere' }"]);
    }
    for (const options of ['x', null, 0n]) {
      const blueprint = { transform3d: {}, mesh3d: options } as unknown as EntityBlueprint;
      rejects(() => this.scene.spawn(blueprint), ['Mesh3D needs options', "{ shape: 'sphere' }"]);
    }
    if (mesh.shape !== 'cube' || mesh.alphaMode !== 'opaque') throw new Error('A refused value changed the mesh');
    mesh.mesh = 'assets/models/hero.gltf#Mesh4294967295/Primitive2';
    mesh.alphaMode = 'mask';
    mesh.shape = 'pyramid';
  }
}
registerComponents({ MeshValueErrors });
