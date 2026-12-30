import type { BodyKind } from '../physics/BodyOptions';
import type { RagdollState } from '../physics/RagdollState';

/** A part of a rig, in the order of the rig file. */
export interface RigPartWire {
  id: number;
  bone: string;
  /** The index of the nearest part above it. */
  above: number | null;
  started: boolean;
  kind: BodyKind;
}

export interface RigWire {
  model: string;
  state: RagdollState;
  settled: boolean;
  parts: RigPartWire[];
}

export interface RigUpdateWire {
  id: number;
  rig: RigWire;
}

/** The rig of a model node of a prefab. `node` is the index of the node of the part. */
export interface PrefabRigWire {
  model: string;
  parts: { node: number; bone: string; above: number | null }[];
}
