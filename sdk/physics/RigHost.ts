import type { BodyKind } from './BodyOptions';

/** The runtime side of a rig. */
export interface RigHost {
  /**
   * Sets the kind of a part as Rust has it, or as a start or a stop of this phase makes it, so the
   * sync sends no edit of the part.
   */
  setPart(id: number, kind: BodyKind, started: boolean): void;
  hasJoint(id: number): boolean;
  startRagdoll(id: number, from: string | null, strength: number): void;
  stopRagdoll(id: number, blend: number): void;
}
