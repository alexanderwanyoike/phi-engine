import type { BodyKind } from './BodyOptions';

/** The runtime side of a rig. */
export interface RigHost {
  /** Sets the kind of a part as Rust has it, so the sync sends no edit of the part. */
  setPart(id: number, kind: BodyKind, started: boolean): void;
}
