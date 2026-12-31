import type { AudioWire } from './AudioWire';
import type { DisplayWire } from './DisplayWire';
import type { SavesWire } from './SavesWire';
import type { MainViewsWire } from './MainViewsWire';
import type {
  AnimationModelWire,
  AnimatorUpdateWire,
  AnimatorWire,
  MarkerEventWire,
} from './AnimationWire';
import type { ParticlesUpdateWire, ParticlesWire } from './ParticlesWire';
import type { PrefabRigWire, RigUpdateWire } from './RigWire';
import { type WirePhysicsData } from './PhysicsWire';
import type { WireInterpolatedPose2D, WireInterpolatedPose3D } from './InterpolationHistory';
import type { AssetStateWire } from './AssetStateWire';
import type { InputSnapshotWire } from './InputSnapshotWire';
import type { SettingsSaveState } from '../settings/SettingsSaveState';
import type { PauseReason } from '../game/PauseReason';
import type { ViewportWire } from './ViewportWire';
import type { VibrationWire } from './VibrationWire';
import type { UiEventWire } from './UiEventWire';
import type { WireTransforms, WireTransformUpdate } from './WireTransforms';
import { type ImageSizesWire } from './ImageSizes';
import { type WireRenderData } from './RenderWire';
import type { WireEntityUpdate } from './WireEntityUpdate';

export interface WireEntity extends WireTransforms, WirePhysicsData, WireRenderData {
  id: number;
  parent: number | null;
  name: string | null;
  tag: string | null;
  hidden?: true;
  animator?: AnimatorWire;
  particles?: ParticlesWire;
  scripts?: { component: string; props: Record<string, unknown> }[];
}

export type WirePrefabNode = Omit<WireEntity, 'id' | 'parent'> & {
  parent_index: number | null;
  rig?: PrefabRigWire;
};
export interface WireBodyPose2D {
  id: number;
  position: [number, number];
  rotation: number;
  linear_velocity: [number, number];
  angular_velocity: number;
}

export interface WireBodyPose3D {
  id: number;
  position: [number, number, number];
  rotation: [number, number, number, number];
  linear_velocity: [number, number, number];
  angular_velocity: [number, number, number];
}

export interface WirePhysicsEvent {
  kind: 'trigger_enter' | 'trigger_exit' | 'contact_enter' | 'contact_exit';
  first: number;
  second: number;
}

export interface StepInputWire {
  phase: 'fixed_update' | 'physics' | 'markers' | 'update' | 'end_scene';
  dt: number;
  fixed_dt: number;
  fixed_fraction: number;
  interpolation_enabled: boolean;
  elapsed: number;
  frame: number;
  paused: boolean;
  pause_reason: PauseReason | null;
  input: InputSnapshotWire;
  viewport: ViewportWire;
  /** The element events of this frame, in the update phase only. */
  ui_events: UiEventWire[];
  can_quit: boolean;
  collision_layers: readonly string[];
  views: MainViewsWire;
  sound_paths?: string[];
  audio?: AudioWire;
  saves?: SavesWire;
  /** The state of the last save of the settings. */
  settings_save: SettingsSaveState;
  vibration: VibrationWire;
  /** Only in the first step, after a change and after a step that failed. */
  display?: DisplayWire;
  /** The current data of the entities that the scripts have not accepted, in tree order. */
  new_entities: WireEntity[];
  image_sizes: ImageSizesWire;
  prefabs: Record<string, WirePrefabNode[]> | null;
  asset_states: AssetStateWire[];
  animation_models: Record<string, AnimationModelWire> | null;
  animator_updates: AnimatorUpdateWire[];
  /** The particles of the known entities whose particles changed. */
  particles_updates: ParticlesUpdateWire[];
  /** The rigs that changed since the scripts accepted them. Rust leaves out an empty list. */
  rig_updates?: RigUpdateWire[];
  world_links: { id: number; use_local: boolean }[];
  local_transforms: WireTransformUpdate[];
  /** The components that other tools changed after the scripts last had them. */
  entity_updates: WireEntityUpdate[];
  /** The entities whose 3D transform the scripts read on demand in this phase. Rust leaves out an empty list. */
  local_reads?: number[];
  removed_ids: number[];
  /**
   * The links that the scripts do not have, or can have wrong. `after` is the child before the
   * entity, or `null` for a root and for the first child.
   */
  parent_updates: { id: number; parent: number | null; after: number | null }[];
  body_poses: WireBodyPose3D[];
  body_poses_2d: WireBodyPose2D[];
  physics_events?: WirePhysicsEvent[];
  /** The markers of the fixed step, in the markers phase only. */
  marker_events?: MarkerEventWire[];
  interpolated_poses: WireInterpolatedPose3D[];
  interpolated_poses_2d: WireInterpolatedPose2D[];
  rejected_spawns: number[];
  /** Entities that left the world without a script despawn and refused spawns, sorted by id. */
  dead_ids: number[];
  last_step_failed: boolean;
}

export interface OutCommand {
  op: string;
  [key: string]: unknown;
}

export type SpawnCommand =
  | (OutCommand & { op: 'spawn'; local_id: number; parent: number | null })
  | (OutCommand & { op: 'spawn_prefab'; local_ids: number[]; parent: number | null; path: string });

export function spawnIds(command: SpawnCommand): number[] {
  return command.op === 'spawn' ? [command.local_id] : command.local_ids;
}

export type TreeCommand =
  | { op: 'despawn'; id: number }
  | { op: 'set_parent'; id: number; parent: number | null; keep_world: boolean }
  | { op: 'set_world_position'; id: number; position2d: [number, number] }
  | { op: 'set_world_position'; id: number; position3d: [number, number, number] };
