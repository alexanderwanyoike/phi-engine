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

export interface AnimatorWire extends ClipWire {
  model: string;
  targets?: readonly string[];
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
}

export interface PlayAnimationWire {
  id: number;
  clip: string;
  from: string | null;
  crossfade: number;
  speed: number;
  loop: boolean;
  time: number | null;
}
