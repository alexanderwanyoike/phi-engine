import { Color, Vector3 } from 'phi-engine/math';
import { Particles, type EmitterPatch } from 'phi-engine/particles';
import { Component } from 'phi-engine/scene';

import { RiftSparks } from '../level/rift-sparks';
import { WraithInk } from './wraith-ink';

function expectError(call: () => void, kind: typeof Error, message: string): void {
  try {
    call();
  } catch (error) {
    if (!(error instanceof kind) || error.message !== message) throw error;
    return;
  }
  throw new Error(`Expected ${kind.name}: ${message}`);
}

/** Checks that each wrong call throws at the call, with the message of the HLDD. */
export class CallErrors extends Component {
  override onStart(): void {
    const ink = this.get(WraithInk);
    if (!ink) throw new Error('The wraith has no ink.');
    const plume = ink.emitter('plume');
    const set = (patch: unknown) => () => plume.set(patch as EmitterPatch);
    expectError(
      set({ spred: 6 }),
      TypeError,
      "ParticleEmitter.set does not know the option 'spred'. Did you mean 'spreadDegrees'?",
    );
    expectError(
      set({ emitting: false }),
      TypeError,
      "ParticleEmitter.set does not take 'emitting'. Use emitter.emitting = false.",
    );
    expectError(set({ rate: -4 }), RangeError, 'ParticleEmitter.set needs a rate of 0 or more. It got -4.');
    expectError(
      set({ spreadDegrees: 200 }),
      RangeError,
      'ParticleEmitter.set needs a spreadDegrees from 0 to 180. It got 200.',
    );
    expectError(
      set({ lifetime: 'long' }),
      TypeError,
      'ParticleEmitter.set needs a number or [min, max] for lifetime, such as [1.5, 2.5]. It got "long".',
    );
    expectError(
      set({ speed: [2, 1] }),
      RangeError,
      'ParticleEmitter.set needs a speed with min at most max, such as [1, 2]. It got [2, 1].',
    );
    expectError(
      set({ gravity: [0, -9.8, 0] }),
      TypeError,
      'ParticleEmitter.set needs a Vector3 for gravity, such as new Vector3(0, -9.8, 0). It got an array of 3 values.',
    );
    expectError(
      set({ axis: Vector3.Zero }),
      RangeError,
      'ParticleEmitter.set needs an axis that is not zero. It got (0, 0, 0).',
    );
    expectError(
      set({ emissionShape: { kind: 'cube' } }),
      TypeError,
      'ParticleEmitter.set needs an emissionShape kind of point, sphere, sphere_surface, box or ring. It got "cube".',
    );
    expectError(
      set({ color: new Color(1, 1, 1, 2) }),
      RangeError,
      'ParticleEmitter.set needs a color with r, g and b of 0 or more and a from 0 to 1, such as new Color(1, 0.5, 0.2, 1). It got (1, 1, 1, 2).',
    );
    expectError(
      set({ alpha: [[0, 1], [1, 2]] }),
      RangeError,
      'ParticleEmitter.set needs an alpha from 0 to 1. It got 2.',
    );
    expectError(
      set({ alpha: [[0.5, 1], [0.2, 0]] }),
      RangeError,
      'ParticleEmitter.set needs the t of each alpha key from 0 to 1 in order. It got 0.2.',
    );
    expectError(
      set({ alpha: 1 }),
      TypeError,
      'ParticleEmitter.set needs [t, value] keys for alpha, such as [[0, 1], [1, 0]]. It got 1.',
    );
    expectError(
      set({ size: { start: 0.2 } }),
      TypeError,
      'ParticleEmitter.set needs a number, [min, max] or { start, curve } for size, such as 0.2. It got an object.',
    );
    expectError(
      set({ size: { start: 0, curve: [[0, 1]] } }),
      RangeError,
      'ParticleEmitter.set needs a size.start of more than 0. It got 0.',
    );
    expectError(
      set({ color: [[1, new Color(1, 1, 1, 1)], [0, new Color(1, 1, 1, 1)]] }),
      RangeError,
      'ParticleEmitter.set needs the t of each color key from 0 to 1 in order. It got 0.',
    );
    expectError(
      set({ color: '#ff0000' }),
      TypeError,
      'ParticleEmitter.set needs a Color for color, such as new Color(1, 0.5, 0.2, 1). It got "#ff0000".',
    );
    expectError(
      set({ flipbook: { columns: 2, rows: 2, strtFrame: 1 } }),
      TypeError,
      "ParticleEmitter.set does not know the option 'flipbook.strtFrame'. Did you mean 'flipbook.startFrame'?",
    );
    expectError(
      set({ bursts: [{ time: 0, count: 0.5 }] }),
      RangeError,
      'ParticleEmitter.set needs a whole bursts[0].count of 1 or more. It got 0.5.',
    );
    expectError(
      set({ draw: { kind: 'velocity', stretch: 0 } }),
      RangeError,
      'ParticleEmitter.set needs a draw.stretch of more than 0. It got 0.',
    );
    expectError(
      set({ shape: 'star' }),
      TypeError,
      'ParticleEmitter.set needs a shape of quad, circle, ring, diamond or triangle. It got "star".',
    );
    expectError(
      () => plume.burst('24' as unknown as number),
      TypeError,
      'ParticleEmitter.burst needs a number for count, such as 24. It got "24".',
    );
    expectError(
      () => plume.burst(-1),
      RangeError,
      'ParticleEmitter.burst needs a whole count of 0 or more, such as 24. It got -1.',
    );
    expectError(
      () => {
        plume.emitting = 'yes' as unknown as boolean;
      },
      TypeError,
      'ParticleEmitter.emitting needs true or false. It got "yes".',
    );
    expectError(
      () => {
        ink.tint = new Color(-1, 0, 0, 1);
      },
      RangeError,
      'Particles.tint needs a color with r, g and b of 0 or more and a from 0 to 1, such as new Color(1, 0.5, 0.2, 1). It got (-1, 0, 0, 1).',
    );
    expectError(
      () => ink.emitter('trial' as 'trail'),
      Error,
      "Particles of assets/effects/wraith-ink.vfx has no emitter 'trial'. Did you mean 'trail'?",
    );
    expectError(
      () => this.get(RiftSparks),
      Error,
      "get(Particles.of('assets/effects/rift-sparks.vfx')) found the Particles of assets/effects/wraith-ink.vfx.",
    );
    expectError(
      () => Particles.of(42 as unknown as 'assets/effects/wraith-ink.vfx'),
      TypeError,
      "Particles.of needs an effect path, such as 'assets/effects/hit-burst.vfx'. It got 42.",
    );
    expectError(
      () => this.get('x' as unknown as typeof RiftSparks),
      TypeError,
      'get() needs a data class, Animator.of(model) or Particles.of(effect).',
    );
    expectError(
      () => this.entity.get(7 as unknown as typeof RiftSparks),
      TypeError,
      'get() needs a data class, Animator.of(model) or Particles.of(effect).',
    );
    expectError(
      () => this.get({} as unknown as typeof RiftSparks),
      TypeError,
      'get() needs a data class, Animator.of(model) or Particles.of(effect).',
    );
  }
}
