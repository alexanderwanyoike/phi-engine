import type { EffectPath } from 'phi-engine/assets';
import type { SceneAccessor } from 'phi-engine/scene';

// phi types wrote phi-names.d.ts for a project with 30 effects. TypeScript checks a union
// discriminant only up to 25 members, so a path that is not a literal needs its own case.

declare const scene: SceneAccessor;
declare const effect: EffectPath;

scene.spawn({ particles: { effect } });
scene.spawn({ particles: { effect, tint: undefined, despawnWhenDone: true } });
scene.spawn({
  particles: { effect: 'assets/effects/effect-01.vfx', emitters: { spark: { rate: 20 } } },
});
scene.spawn({
  // @ts-expect-error A misspelt emitter name of a literal path.
  particles: { effect: 'assets/effects/effect-01.vfx', emitters: { sparc: { rate: 20 } } },
});
scene.spawn({
  // @ts-expect-error A misspelt emitter name of a path that is not a literal.
  particles: { effect, emitters: { sparc: { rate: 20 } } },
});
// @ts-expect-error A misspelt effect path.
scene.spawn({ particles: { effect: 'assets/effects/effect-31.vfx' } });
