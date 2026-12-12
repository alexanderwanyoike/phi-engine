import type { EngineOutputBus } from '../runtime/EngineOutputBus';

/** The commands that an Animator and its layers send. */
export type AnimationBus = Pick<
  EngineOutputBus,
  'playAnimation' | 'setAnimationLayer' | 'stopAnimation'
>;
