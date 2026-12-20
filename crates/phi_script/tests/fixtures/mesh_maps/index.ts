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

/** Writes one map field in each update, so each write must send its own change. */
class MapSteps extends Component {
  private updates = 0;

  override onUpdate(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh) throw new Error('A mesh is required.');
    this.updates += 1;
    if (this.updates === 1) mesh.metallicRoughnessTexture = 'assets/images/metal.png';
    if (this.updates === 2) mesh.occlusionTexture = { renderTexture: 'view' };
    if (this.updates === 3) mesh.occlusionStrength = 0.5;
    if (this.updates === 4) mesh.normalTexture = 'assets/images/normal.png';
    if (this.updates === 5) mesh.normalScale = -2;
  }
}

/** Spawns a plane with the three maps and their values. */
class MapSpawner extends Component {
  override onStart(): void {
    this.scene.spawn({
      name: 'Mapped',
      mesh3d: {
        shape: 'plane',
        metallicRoughnessTexture: 'assets/images/metal.png',
        occlusionTexture: { renderTexture: 'view' },
        occlusionStrength: 0.5,
        normalTexture: 'assets/images/normal.png',
        normalScale: -2,
      },
    });
  }
}

/** Throws unless `call` throws a RangeError with exactly `message`. */
function expectRangeError(call: () => void, message: string): void {
  try {
    call();
  } catch (error) {
    if (!(error instanceof RangeError) || error.message !== message) throw error;
    return;
  }
  throw new Error(`Expected RangeError: ${message}`);
}

/** Sends bad scales and strengths. Each one throws at the call, and the mesh keeps its values. */
class MapValueErrors extends Component {
  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh) throw new Error('A mesh is required.');
    for (const value of [NaN, Infinity, Number.MAX_VALUE]) {
      expectRangeError(
        () => {
          mesh.normalScale = value;
        },
        `Mesh3D.normalScale needs a finite number, such as 1. It got ${value}.`,
      );
    }
    for (const value of [1.5, -0.1, NaN]) {
      expectRangeError(
        () => {
          mesh.occlusionStrength = value;
        },
        `Mesh3D.occlusionStrength needs a number from 0 to 1, such as 1. It got ${value}.`,
      );
    }
    expectRangeError(
      () => new Mesh3D({ occlusionStrength: 2 }),
      'Mesh3D.occlusionStrength needs a number from 0 to 1, such as 1. It got 2.',
    );
    mesh.normalScale = -0.75;
  }
}

/** Changes the mesh source, which removes all five texture links and the screen mapping. */
class SourceChange extends Component {
  override onStart(): void {
    const mesh = this.get(Mesh3D);
    if (!mesh) throw new Error('A mesh is required.');
    mesh.shape = 'sphere';
  }
}

registerComponents({
  MapSetter,
  MapSpawner,
  MapSteps,
  MapValueErrors,
  MetalShift,
  SourceChange,
});
