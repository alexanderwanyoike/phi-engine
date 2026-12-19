import { Color, Vector3 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';

import { WraithInk } from './wraith-ink';

/** Makes in its first update the particles changes that the agent test makes over RPC. */
export class InkTwin extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    const ink = this.get(WraithInk);
    if (!ink || this.updates !== 1) return;
    ink.tint = new Color(1, 0.5, 0.25, 1);
    ink.emitter('plume').set({
      max: 512,
      rate: 30,
      ratePerUnit: 2,
      bursts: [{ time: 0, count: 4 }],
      duration: 2,
      loop: true,
      prewarm: 0,
      lifetime: [0.4, 0.6],
      emissionShape: { kind: 'ring', radius: 0.5, thickness: 0.1 },
      axis: new Vector3(0, 0, 1),
      direction: new Vector3(0, 1, 0),
      spreadDegrees: 20,
      speed: 1,
      inheritVelocity: 0.5,
      gravity: new Vector3(0, -2, 0),
      drag: 0.25,
      radialAcceleration: 1,
      tangentialAcceleration: -1,
      size: { start: [0.1, 0.2], curve: [[0, 1], [1, 0]] },
      rotationDegrees: [0, 360],
      spinDegrees: 90,
      color: [
        [0, new Color(2, 1, 0.5, 1)],
        [1, new Color(0, 0, 0, 0)],
      ],
      alpha: [
        [0, 1],
        [1, 0],
      ],
      emissive: 2,
      draw: { kind: 'velocity', stretch: 0.5 },
      image: 'assets/images/ink.png',
      filter: 'pixelated',
      flipbook: { columns: 2, rows: 2, frames: 3, fps: 12, startFrame: 1, randomStart: true },
      blend: 'alpha',
      space: 'world',
      softDistance: 0.25,
    });
    const trail = ink.emitter('trail');
    trail.emitting = true;
    trail.burst(3);
  }
}
