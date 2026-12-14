import type { TextureLink } from 'phi-engine/render';
import { Component, Mesh3D, registerComponents, type TextureMapping } from 'phi-engine/scene';

class MeshTextureLinks extends Component {
  private updates = 0;

  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (
      !mesh ||
      mesh.baseColorTexture !== 'assets/models/triangle.glb#Texture0' ||
      typeof mesh.emissiveTexture !== 'object' ||
      mesh.emissiveTexture?.renderTexture !== 'view' ||
      mesh.textureMapping !== 'screen'
    ) {
      throw new Error('The material texture links did not reach the script.');
    }
    try {
      new Mesh3D({ textureMapping: null as unknown as TextureMapping });
      throw new Error('The mesh accepted null texture mapping.');
    } catch (error) {
      if (!(error instanceof Error) || !error.message.includes('Mesh3D.textureMapping') ||
          !error.message.includes('null') || !error.message.includes('such as')) throw error;
    }
    mesh.roughness = 0.75;
    mesh.baseColorTexture = mesh.baseColorTexture;
    this.scene.spawn({
      name: 'Screen',
      mesh3d: {
        shape: 'plane',
        baseColorTexture: { renderTexture: 'view' },
        emissiveTexture: 'assets/base.png',
        textureMapping: 'screen',
      },
    });
    try {
      mesh.baseColorTexture = 'assets/audio/tone.wav' as TextureLink;
      throw new Error('The mesh accepted a sound path.');
    } catch (error) {
      if (!(error instanceof Error) || !error.message.includes('Mesh3D.baseColorTexture')) {
        throw error;
      }
    }
  }

  override onUpdate(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh) throw new Error('A mesh is required.');
    this.updates += 1;
    if (this.updates === 2) {
      mesh.baseColorTexture = 'assets/base.png';
      mesh.emissiveTexture = null;
      mesh.textureMapping = 'mesh';
    }
    if (this.updates === 3) {
      mesh.baseColorTexture = { renderTexture: 'view' };
      mesh.emissiveTexture = 'assets/base.png';
      mesh.textureMapping = 'screen';
    }
    if (this.updates === 4) mesh.shape = 'cube';
  }
}

registerComponents({ MeshTextureLinks });
