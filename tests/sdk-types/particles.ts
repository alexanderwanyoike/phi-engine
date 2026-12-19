import type { EffectPath } from 'phi-engine/assets';
import { Particles, type EmitterName, type ParticleEmitter } from 'phi-engine/particles';
import type { Entity, SceneAccessor } from 'phi-engine/scene';

declare const entity: Entity;
declare const scene: SceneAccessor;

const WraithInk = Particles.of('assets/effects/wraith-ink.vfx');
const ink: Particles<'assets/effects/wraith-ink.vfx'> | null = entity.get(WraithInk);
export const trail: ParticleEmitter | undefined = ink?.emitter('trail');
ink?.emitter('plume');

// @ts-expect-error A misspelt effect path.
Particles.of('assets/effects/wraith-inc.vfx');
// @ts-expect-error A model path is not an effect path.
Particles.of('assets/models/hero.glb');
// @ts-expect-error A misspelt emitter name.
ink?.emitter('trial');
// @ts-expect-error The names follow the effect, and ring is an emitter of hit-burst.
ink?.emitter('ring');

const burst = entity.get(Particles.of('assets/effects/hit-burst.vfx'));
burst?.emitter('ring');
// @ts-expect-error The names follow the effect, and plume is an emitter of wraith-ink.
burst?.emitter('plume');

export const effect: EffectPath = 'assets/effects/hit-burst.vfx';
// @ts-expect-error A misspelt effect path.
export const misspelt: EffectPath = 'assets/effects/hit-brust.vfx';
export const shards: EmitterName<'assets/effects/hit-burst.vfx'> = 'shards';
// @ts-expect-error trail is not an emitter of hit-burst.
export const wrongEmitter: EmitterName<'assets/effects/hit-burst.vfx'> = 'trail';

scene.spawn({
  particles: { effect: 'assets/effects/wraith-ink.vfx', emitters: { trail: { rate: 20 } } },
});
// @ts-expect-error A misspelt effect path in a blueprint.
scene.spawn({ particles: { effect: 'assets/effects/wraith-inc.vfx' } });
scene.spawn({
  // @ts-expect-error A misspelt emitter name in a blueprint.
  particles: { effect: 'assets/effects/wraith-ink.vfx', emitters: { trial: { rate: 20 } } },
});
scene.spawn({
  // @ts-expect-error The names follow the effect in a blueprint too.
  particles: { effect: 'assets/effects/wraith-ink.vfx', emitters: { ring: { rate: 20 } } },
});

declare const anyEffect: EffectPath;
scene.spawn({ particles: { effect: anyEffect, despawnWhenDone: true } });

export const inkError: string | null | undefined = ink?.error;
if (ink) {
  // @ts-expect-error The error is read-only.
  ink.error = null;
}
ink?.reset();
