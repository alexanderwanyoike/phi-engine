import { Component, Mesh3D, registerComponents } from 'phi-engine/scene';

function rejectsCutoff(call: () => void, value: number): void {
  try {
    call();
  } catch (error) {
    if (error instanceof RangeError && error.message.includes(String(value)) && error.message.includes('0.5')) {
      return;
    }
    throw error;
  }
  throw new Error(`Mesh3D accepted cutoff ${value}`);
}

export class MeshAlphaError extends Component {
  override onStart(): void {
    const mesh = new Mesh3D();
    for (const cutoff of [-0.25, Number.NaN, Number.POSITIVE_INFINITY, Number.MAX_VALUE]) {
      rejectsCutoff(() => new Mesh3D({ alphaCutoff: cutoff }), cutoff);
      rejectsCutoff(() => { mesh.alphaCutoff = cutoff; }, cutoff);
    }
    mesh.alphaCutoff = 2;
    if (mesh.alphaCutoff !== 2) {
      throw new Error('A cutoff above one is valid.');
    }
  }
}
registerComponents({ MeshAlphaError });
