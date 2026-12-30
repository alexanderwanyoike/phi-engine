import type { BodyKind } from './BodyOptions';
import type { ClothChange } from './ClothLink';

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
  setCloth(id: number, cloth: string, change: ClothChange): void;
  /** The layers of phi.toml. */
  readonly collisionLayers: readonly string[];
}
