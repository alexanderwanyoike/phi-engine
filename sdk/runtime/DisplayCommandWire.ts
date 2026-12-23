import type { DisplayPatch } from '../settings/DisplayPatch';

export type DisplayCommandWire =
  | {
      readonly op: 'apply_display';
      readonly patch: DisplayPatch;
      readonly confirm_seconds?: number;
    }
  | { readonly op: 'confirm_display' | 'revert_display' };
