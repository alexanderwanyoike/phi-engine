import { Body3D, Physics } from 'phi-engine/physics';
import { Component, registerComponents } from 'phi-engine/scene';

class Mover extends Component {
  private frame = 0;

  override onUpdate(): void {
    this.frame += 1;
    if (this.entity.get(Body3D)) {
      if (this.frame === 2) this.transform3d.x = 7;
      if (this.frame === 3) this.transform2d.x = Physics.interpolatedPosition(this.entity)?.x ?? -1;
      return;
    }
    if (this.frame === 2) this.transform2d.x = 4;
    if (this.frame === 3) this.transform3d.y = 7;
  }
}

registerComponents({ Mover });

const host = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
const step = host.__phiStep;
let frame = 0;
host.__phiStep = (payload) => {
  const commands = step(payload);
  if ((JSON.parse(payload) as { phase: string }).phase === 'update') {
    frame += 1;
    if (frame === 2) throw new Error('Rejected after flush');
  }
  return commands;
};
