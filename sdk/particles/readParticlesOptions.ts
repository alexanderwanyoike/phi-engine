import { describeOption } from '../runtime/describeOption';
import { checkOptions } from '../runtime/checkOptions';
import type { SpawnParticlesWire } from '../runtime/ParticlesWire';
import type { ParticlesOptions } from './ParticlesOptions';
import { boolValue, colorValue, numberValue } from './particleValues';
import { readEmitterPatch } from './readEmitterPatch';

const CALL = 'this.scene.spawn particles';

const fields = Object.keys({
  effect: true,
  playing: true,
  seed: true,
  tint: true,
  despawnWhenDone: true,
  emitters: true,
} satisfies Record<keyof ParticlesOptions, true>);

const readSeed = numberValue({ min: 0, max: 4294967295, whole: true }, '7');

function readEmitters(emitters: unknown): Record<string, Record<string, unknown>> {
  if (emitters === null || typeof emitters !== 'object' || Array.isArray(emitters)) {
    throw new TypeError(
      `${CALL} needs a patch for each emitter name in emitters, such as { plume: { rate: 20 } }. It got ${describeOption(emitters)}.`,
    );
  }
  return Object.fromEntries(
    Object.entries(emitters as Record<string, unknown>).map(([name, patch]) => {
      if (patch !== null && typeof patch === 'object' && Object.hasOwn(patch, 'emitting')) {
        throw new TypeError(
          `${CALL} does not take 'emitters.${name}.emitting'. Use emitter.emitting = true after the spawn.`,
        );
      }
      return [name, readEmitterPatch(patch, CALL, `emitters.${name}.`)];
    }),
  );
}

/**
 * Checks the particles of a blueprint, and gives them in the form of the `particles` field of a
 * scene file. Rust checks the emitter names and the patches against the effect file. With a
 * loaded effect, a bad name or patch refuses the spawn. Before the load, the spawn goes through,
 * and the error goes into the particles state when the effect loads.
 */
export function readParticlesOptions(options: unknown): SpawnParticlesWire {
  checkOptions(CALL, options, fields, "{ effect: 'assets/effects/hit-burst.vfx' }");
  const { effect, playing, seed, tint, despawnWhenDone, emitters } = (options ?? {}) as Record<
    string,
    unknown
  >;
  if (typeof effect !== 'string' || effect.length === 0) {
    throw new TypeError(
      `${CALL} needs an effect path, such as 'assets/effects/hit-burst.vfx'. It got ${describeOption(effect)}.`,
    );
  }
  const wire: SpawnParticlesWire = { effect };
  if (playing !== undefined) wire.playing = boolValue(playing, 'playing', CALL) as boolean;
  if (seed !== undefined) wire.seed = readSeed(seed, 'seed', CALL) as number;
  if (tint !== undefined) wire.tint = colorValue(CALL, tint, 'tint');
  if (despawnWhenDone !== undefined) {
    wire.despawn_when_done = boolValue(despawnWhenDone, 'despawnWhenDone', CALL) as boolean;
  }
  if (emitters !== undefined) wire.emitters = readEmitters(emitters);
  return wire;
}
