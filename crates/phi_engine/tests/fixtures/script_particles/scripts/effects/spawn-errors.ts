import { Color } from 'phi-engine/math';
import type { ParticlesOptions } from 'phi-engine/particles';
import { Component } from 'phi-engine/scene';

import { expectError } from '../expect-error';

/** Checks that each wrong particles field of a spawn throws at the spawn call. */
export class SpawnErrors extends Component {
  override onStart(): void {
    const spawn = (particles: unknown) => () => {
      this.scene.spawn({ name: 'Refused', particles: particles as ParticlesOptions });
    };
    const effect = 'assets/effects/wraith-ink.vfx';
    expectError(
      spawn({ effect, despawn: true }),
      TypeError,
      "this.scene.spawn particles does not know the option 'despawn'. Did you mean 'despawnWhenDone'?",
    );
    expectError(
      spawn(null),
      TypeError,
      "this.scene.spawn particles needs options, such as { effect: 'assets/effects/hit-burst.vfx' }. It got null.",
    );
    expectError(
      spawn({ playing: true }),
      TypeError,
      "this.scene.spawn particles needs an effect path, such as 'assets/effects/hit-burst.vfx'. It got undefined.",
    );
    expectError(
      spawn({ effect, seed: -1 }),
      RangeError,
      'this.scene.spawn particles needs a whole seed from 0 to 4294967295. It got -1.',
    );
    expectError(
      spawn({ effect, tint: new Color(-1, 0, 0, 1) }),
      RangeError,
      'this.scene.spawn particles needs a tint with r, g and b of 0 or more and a from 0 to 1, such as new Color(1, 0.5, 0.2, 1). It got (-1, 0, 0, 1).',
    );
    expectError(
      spawn({ effect, emitters: [] }),
      TypeError,
      'this.scene.spawn particles needs a patch for each emitter name in emitters, such as { plume: { rate: 20 } }. It got an array of 0 values.',
    );
    expectError(
      spawn({ effect, emitters: { plume: { spred: 4 } } }),
      TypeError,
      "this.scene.spawn particles does not know the option 'emitters.plume.spred'. Did you mean 'emitters.plume.spreadDegrees'?",
    );
    expectError(
      spawn({ effect, emitters: { trail: { emitting: true } } }),
      TypeError,
      "this.scene.spawn particles does not take 'emitters.trail.emitting'. Use emitter.emitting = true after the spawn.",
    );
    expectError(
      spawn({ effect, emitters: { trail: { rate: -1 } } }),
      RangeError,
      'this.scene.spawn particles needs an emitters.trail.rate of 0 or more. It got -1.',
    );
  }
}
