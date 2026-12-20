export interface ClipWire {
  clip: string | null;
  from: string | null;
  time: number;
  length: number;
  speed: number;
  loop: boolean;
  finished: boolean;
  clip_label?: string | null;
}

export interface AnimationLayerWire extends ClipWire {
  name: string;
  bones: readonly string[];
  weight: number;
}

export interface AnimatorWire extends ClipWire {
  model: string;
  targets?: readonly string[];
  /** The marker names of all clips, sorted. Rust sends them only when they change. */
  markers?: readonly string[];
  /** From the bottom to the top. */
  layers?: readonly AnimationLayerWire[];
}

/** A marker that a clock passed in the last fixed step. */
export interface MarkerEventWire {
  /** The animator entity. */
  id: number;
  name: string;
  clip: string;
  clip_file: string;
  layer: string | null;
  time: number;
  weight: number;
}

export interface AnimatorUpdateWire {
  id: number;
  animator: AnimatorWire;
}

export interface AnimationClipWire {
  name: string;
  label: string;
  length: number;
  tracks: Readonly<Record<string, string>>;
}

export interface AnimationModelWire {
  clips: readonly AnimationClipWire[];
  /** The node names of the model, each one time, in depth-first order. */
  bones: readonly string[];
}

export interface PlayAnimationWire {
  id: number;
  clip: string;
  from: string | null;
  crossfade: number;
  speed: number;
  loop: boolean;
  time: number | null;
  layer: string | null;
}

export interface SetAnimationLayerWire {
  id: number;
  layer: string;
  bones: readonly string[] | null;
  weight: number | null;
}

export interface StopAnimationWire {
  id: number;
  layer: string;
  crossfade: number;
}
