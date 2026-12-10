import type { ModelPath } from '../assets/ModelPath';

/** Options for a clip. Supply F when the clip comes from a second model file. */
export type PlayOptions<F extends ModelPath = never> = {
  /** Fade time in seconds, 0 or more. The default is 0 (no fade). */
  crossfade?: number;
  /** Time multiplier, 0 or more. The default is 1. Speed 0 holds the pose. */
  speed?: number;
  /** Repeat the clip. The default is false. */
  loop?: boolean;
  /** Clip time in seconds, from 0 to the clip length. By default a new or finished clip starts at 0. A clip that still plays keeps its time. */
  time?: number;
} & ([F] extends [never]
  ? { from?: never }
  : {
      /** Path of the second model file, which must be loaded. */
      from: F;
    });
