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

/** A piece of cloth of a rig, in the order of the rig file. */
export interface ClothWire {
  name: string;
  enabled: boolean;
}

export interface RigWire {
  model: string;
  state: RagdollState;
  settled: boolean;
  parts: RigPartWire[];
  /** `null` while the cloth plugin is off. */
  cloth: ClothWire[] | null;
}

export interface RigUpdateWire {
  id: number;
  rig: RigWire;
}

/** The rig of a model node of a prefab. `node` is the index of the node of the part. */
export interface PrefabRigWire {
  model: string;
  parts: { node: number; bone: string; above: number | null }[];
  cloth: ClothWire[] | null;
}
