import type { WirePhysicsData } from './PhysicsWire';
import type { WireRenderData } from './RenderWire';
import type { WireTransforms } from './WireTransforms';

export type WireDataKey =
  | 'transform2d'
  | 'transform3d'
  | 'sprite2d'
  | 'mesh3d'
  | 'texture_camera2d'
  | 'texture_camera3d'
  | 'view_layer'
  | 'point_light'
  | 'spot_light'
  | 'body'
  | 'collider2d'
  | 'collider3d'
  | 'character_body'
  | 'joint'
  | 'hidden';

/**
 * The current value of each component that another tool changed after the scripts last had it.
 * A changed key with no value means that the entity lost the component.
 */
export interface WireEntityUpdate extends WireTransforms, WireRenderData, WirePhysicsData {
  id: number;
  hidden?: true;
  changed: WireDataKey[];
}
