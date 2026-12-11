import type { markChanged } from './internal';

/** The entity of a transform. A script change of the transform marks it for the next flush. */
export interface TransformOwner {
  [markChanged](): void;
}
