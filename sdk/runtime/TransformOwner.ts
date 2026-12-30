import type { markChanged, readOnDemand } from './internal';

/** The entity of a transform. A script change of the transform marks it for the next flush. */
export interface TransformOwner {
  [markChanged](): void;
  /** Gets the transform that Rust gives on demand before a read or a write of a field. */
  [readOnDemand](): void;
}
