import { Component, Mesh3D, registerComponents, Sprite2D } from 'phi-engine/scene';

class Mover extends Component {
  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    if (this.frame === 2) this.transform2d.x = 4;
    if (this.frame === 3) this.transform3d.y = 7;
    if (this.frame === 4) {
      this.transform2d.y = 5;
      this.transform3d.z = 9;
      const mesh = this.get(Mesh3D);
      const sprite = this.get(Sprite2D);
      if (!mesh || !sprite) throw new Error('The mover needs both render components.');
      mesh.visible = false;
      sprite.visible = false;
    }
  }
}

registerComponents({ Mover });

const host = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
const step = host.__phiStep;
let frame = 0;
host.__phiStep = (payload) => {
  const result = step(payload);
  if ((JSON.parse(payload) as { phase: string }).phase !== 'update') return result;
  frame += 1;
  if (frame === 2 || frame === 3) {
    const [command] = JSON.parse(result) as Record<string, unknown>[];
    const expected = frame === 2 ? 'transform2d' : 'transform3d';
    if (command?.op !== 'sync_entity' || Object.keys(command).sort().join() !== `id,op,${expected}`) {
      throw new Error(`Expected only ${expected}. Got ${result}`);
    }
  }
  return result;
};
