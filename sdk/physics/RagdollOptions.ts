import type { BoneName } from '../animation/BoneName';
import type { ModelPath } from '../assets/ModelPath';

export interface StartRagdollOptions<M extends ModelPath> {
  /** 0 is limp, 1 is stiff. The default is 0. */
  strength?: number;
  /** Starts the part on this bone and all parts below it. The default is all parts. */
  from?: BoneName<M>;
}

export interface StopRagdollOptions {
  /** The time in seconds to go back to the clip. The default is 0.2. */
  blend?: number;
}
