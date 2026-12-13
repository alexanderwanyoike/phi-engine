import { Component, Mesh3D, registerComponents, type Entity } from 'phi-engine/scene';

class MoveMesh extends Component {
  private marker!: Entity;

  override onStart(): void {
    this.marker = this.scene.spawn({
      name: 'marker',
      transform3d: { x: 40 },
      mesh3d: { shape: 'sphere' },
    });
  }

  override onUpdate(): void {
    this.marker.transform3d.x += 1;
    if (this.marker.transform3d.x === 43) {
      const mesh = this.marker.get(Mesh3D);
      if (mesh) mesh.visible = false;
    }
  }
}

registerComponents({ MoveMesh });

const bridge = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
const step = bridge.__phiStep;
bridge.__phiStep = (payload) => {
  const result = step(payload);
  const commands = JSON.parse(result) as {
    op: string;
    transform3d?: { x: number };
    mesh3d?: { visible: boolean };
  }[];
  for (const command of commands) {
    if (command.op !== 'sync_entity') continue;
    if (command.transform3d?.x === 42 && command.mesh3d) {
      throw new Error('Moving the marker resent its unchanged mesh');
    }
    if (command.transform3d?.x === 43 && command.mesh3d?.visible !== false) {
      throw new Error('The movement lost a simultaneous visibility change');
    }
  }
  return result;
};
