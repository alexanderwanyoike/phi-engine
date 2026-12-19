import { Component, Mesh3D, registerComponents } from 'phi-engine/scene';

/** Changes only the metallic value of its mesh. */
class MetalShift extends Component {
  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh) throw new Error('A mesh is required.');
    mesh.metallic = 0.25;
  }
}

/** Sets the three maps and their values, then reads them back from the wire on the next step. */
class MapSetter extends Component {
  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh) throw new Error('A mesh is required.');
    mesh.metallicRoughnessTexture = 'assets/images/metal.png';
    mesh.occlusionTexture = { renderTexture: 'view' };
    mesh.normalTexture = 'assets/images/normal.png';
    mesh.normalScale = -2;
    mesh.occlusionStrength = 0.5;
  }

  override onUpdate(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh) throw new Error('A mesh is required.');
    const read = JSON.stringify([
      mesh.metallicRoughnessTexture,
      mesh.occlusionTexture,
      mesh.normalTexture,
      mesh.normalScale,
      mesh.occlusionStrength,
    ]);
    const expected = JSON.stringify([
      'assets/images/metal.png',
      { renderTexture: 'view' },
      'assets/images/normal.png',
      -2,
      0.5,
    ]);
    if (read !== expected) throw new Error(`The wire gave ${read}.`);
  }
}

registerComponents({ MapSetter, MetalShift });
