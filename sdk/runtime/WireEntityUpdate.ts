import type { WireTransforms } from './WireTransforms';

export type WireDataKey = 'transform2d' | 'transform3d';

/**
 * The current value of each component that another tool changed after the scripts last had it.
 * A changed key with no value means that the entity lost the component.
 */
export interface WireEntityUpdate extends WireTransforms {
  id: number;
  changed: WireDataKey[];
}
