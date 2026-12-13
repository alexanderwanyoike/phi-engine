import type { ClipWire } from '../runtime/AnimationWire';
import { assetBridge } from '../runtime/AssetBridge';
import type { PlayOptions } from './PlayOptions';
import { checkAnimationNumber, checkAnimationTime, checkBinding } from './validatePlay';

export type LoosePlayOptions = Omit<PlayOptions, 'from'> & { from?: string };

/** The checked values of one play call, and the clip state that the call gives. */
export interface PreparedClip {
  from: string | null;
  crossfade: number;
  speed: number;
  loop: boolean;
  time: number | null;
  next: ClipWire;
}

function sourceError(file: string): Error | undefined {
  const status = assetBridge.assetState(file);
  if (status?.state === 'loading') {
    return new Error(
      `Animator.play cannot find a ready clip while ${file} loads. Wait for the load to finish.`,
    );
  }
  if (status?.state === 'failed') {
    return new Error(`Animator.play cannot use ${file}. ${status.error}`);
  }
  return undefined;
}

/** Checks a play call on the base or on a layer. It throws before anything changes. */
export function prepareClip(
  model: string,
  targets: readonly string[],
  current: ClipWire,
  clip: string,
  options: LoosePlayOptions,
): PreparedClip {
  const crossfade = options.crossfade === undefined ? 0 : options.crossfade;
  const speed = options.speed === undefined ? 1 : options.speed;
  const loop = options.loop === undefined ? false : options.loop;
  checkAnimationNumber(crossfade, 'crossfade');
  checkAnimationNumber(speed, 'speed');
  if (typeof loop !== 'boolean') {
    throw new TypeError(
      `Animator.play needs a boolean loop flag, such as true. It got ${String(loop)}.`,
    );
  }
  const { from } = options;
  if (from !== undefined && typeof from !== 'string') {
    throw new TypeError(
      `Animator.play needs a model path for from, such as '${model}'. It got ${String(from)}.`,
    );
  }
  const file = from ?? model;
  const source = assetBridge.animationModel(file);
  if (!source) {
    throw (
      sourceError(file) ??
      new Error(`Animator.play needs ${file} to be loaded first. Call Assets.preload(['${file}']).`)
    );
  }
  const selected = source.clips.find((entry) => entry.name === clip);
  if (!selected) {
    const available = source.clips.map((entry) => entry.name).join(', ');
    const hint =
      source.clips.length === 0
        ? "The file has no clips. Load a clip file and use from, such as { from: 'assets/models/moves.glb' }."
        : `It has ${available}.`;
    throw sourceError(file) ?? new Error(`Animator.play found no clip ${clip} in ${file}. ${hint}`);
  }
  if (options.time !== undefined) checkAnimationTime(options.time, selected.length, clip);
  checkBinding(targets, selected.tracks, clip, file, model);
  const repeated = current.clip === clip && current.clip_label === selected.label;
  const finished = !current.loop && current.time >= selected.length;
  const time = Math.min(
    options.time ?? (repeated && !finished ? current.time : 0),
    selected.length,
  );
  return {
    from: from ?? null,
    crossfade,
    speed,
    loop,
    time: options.time ?? null,
    next: {
      clip,
      from: file,
      time,
      length: selected.length,
      speed,
      loop,
      finished: !loop && time >= selected.length,
      clip_label: selected.label,
    },
  };
}
