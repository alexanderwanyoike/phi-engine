import { MeshSource } from './MeshSource';
import type { CharacterBodyOptions } from '../physics/CharacterBodyOptions';
import { Mesh3D } from '../scene/Mesh3D';
import { PointLight } from '../scene/PointLight';
import { SpotLight } from '../scene/SpotLight';
import { Sprite2D } from '../scene/Sprite2D';
import { applyTransform2DValues } from '../scene/Transform2D';
import { applyTransform3DValues } from '../scene/Transform3D';
import { prepareBlueprintTransforms, type PreparedBlueprint } from './prepareBlueprintTransforms';
import type { Component, ComponentClass, ComponentConstructor } from '../scene/Component';
import { validateCollisionLayers } from './validateCollisionLayers';
import { validateRayOptions } from './validateRayOptions';
import type { PrefabPath } from '../scene/PrefabPath';
import type { PrefabSpawnOptions } from '../scene/PrefabSpawnOptions';
import { withCleanupErrors } from './scriptErrors';
import { applyPrefabTransforms } from './applyPrefabTransforms';
import { validatePrefabTransforms } from './validatePrefabTransforms';
import type { Entity } from '../scene/Entity';
import type { ShadowMarkerPatch } from '../scene/ShadowMarkerPatch';
import type { CheckedEntityBlueprint, EntityBlueprintInput } from '../scene/SceneAccessor';
import {
  DATA_MESH,
  DATA_PHYSICS,
  DATA_POINT,
  DATA_SPOT,
  DATA_SPRITE,
  EntityValues,
} from './EntityValues';
import type { ComponentPropsCall } from './componentProps';
import type { EntityWorld } from './EntityWorld';
import { RuntimeEntity } from './RuntimeEntity';
import { Color } from '../math/Color';
import { Quaternion } from '../math/Quaternion';
import { Vector3 } from '../math/Vector3';
import {
  hydratePhysicsData,
  serializePhysicsData,
  spawnPhysicsData,
  type WirePhysicsData,
} from './PhysicsWire';
import { runtimePhysics } from '../physics/Physics';
import type { RayHit } from '../physics/RayHit';
import type { RayOptions } from '../physics/RayOptions';
import { castShape, intersectRay, intersectShape } from './physicsQueries';
import type { ColliderShape3D } from '../physics/ColliderShape3D';
import type { ShapeHit } from '../physics/ShapeHit';
import { InterpolationHistory, type WireInterpolatedPose3D } from './InterpolationHistory';
import type { EngineOutputBus } from './EngineOutputBus';
import type { PostProcessPatch } from '../render/PostProcessPatch';
import {
  attachComponent,
  clearTransformDirty,
  componentName,
  markDataDirty,
  markEntityDestroyed,
  markTransform2dDirty,
  markTransform3dDirty,
  onComponentAttached,
  engineData,
  packTransform2d,
  packTransform3d,
  physicsVelocity,
  queueEntityParent,
  queueEntityWorldPosition,
  rawColor,
  rawEmissive,
  setEntityParent,
  setEntityWorld3dFlat,
  setRawTransform3d,
  updateEntityName,
  updateEntityTag,
  watchEntityData,
} from './internal';
import { assetBridge } from './AssetBridge';
import type { AssetStateWire } from './AssetStateWire';
import type { SoundPath } from '../assets/SoundPath';
import type { InputSnapshotWire } from './InputSnapshotWire';
import type { CursorMode } from '../input/CursorMode';
import { runtimeAudio } from './RuntimeAudio';
import { runtimeCamera } from './RuntimeCamera';
import { runtimeInput } from './RuntimeInput';
import { runtimePostProcess } from './RuntimePostProcess';
import { runtimeGame } from './RuntimeGame';
import { runtimeScene } from './RuntimeScene';
import { runtimeEnvironment } from '../render/Environment';
import type { SkyLightPatch } from '../render/SkyLightPatch';
import type { PauseReason } from '../game/PauseReason';
import { runtimeTime } from './RuntimeTime';
import { interfaceBridge } from './interfaceBridge';
import { runtimeSettings } from './RuntimeSettings';
import type { ViewportWire } from './ViewportWire';
import type { UiEventWire } from './UiEventWire';
import { setLocalTransforms, setWorldTransforms } from './WireTransforms';
import type { WireTransforms, WireTransformUpdate } from './WireTransforms';
import { moveCharacter, type CharacterMovement } from './moveCharacter';
import { spriteFromWire, spriteToWire, type SpriteWire } from './SpriteWire';
import { syncImageSizes, type ImageSizesWire } from './ImageSizes';

function serializeMesh3D(mesh: Mesh3D) {
  return {
    ...mesh[MeshSource],
    albedo: mesh[rawColor].toArray(),
    metallic: mesh.metallic,
    roughness: mesh.roughness,
    emissive: mesh[rawEmissive].toArray(),
    emissive_strength: mesh.emissiveStrength,
    alpha_mode: mesh.alphaMode,
    alpha_cutoff: mesh.alphaCutoff,
    double_sided: mesh.doubleSided,
    visible: mesh.visible,
  };
}

function deserializeMesh3D(mesh: ReturnType<typeof serializeMesh3D>): Mesh3D {
  const result = new Mesh3D({
    albedo: new Color(...mesh.albedo),
    metallic: mesh.metallic,
    roughness: mesh.roughness,
    emissive: new Color(...mesh.emissive),
    emissiveStrength: mesh.emissive_strength,
    alphaMode: mesh.alpha_mode,
    alphaCutoff: mesh.alpha_cutoff,
    doubleSided: mesh.double_sided,
    visible: mesh.visible,
  });
  result[MeshSource] = 'mesh' in mesh ? { mesh: mesh.mesh } : { shape: mesh.shape };
  return result;
}

function serializeSpotLight(light: SpotLight) {
  return {
    color: light[rawColor].toArray(),
    intensity: light.intensity,
    range: light.range,
    inner_angle: light.innerAngle,
    outer_angle: light.outerAngle,
    shadows: light.shadows,
    shadow_depth_bias: light.shadowDepthBias,
    shadow_normal_bias: light.shadowNormalBias,
  };
}

interface WireEntity extends WireTransforms, WirePhysicsData {
  id: number;
  parent: number | null;
  world_transform2d?: WireTransforms['transform2d'];
  world_transform3d?: WireTransforms['transform3d'];
  name: string | null;
  tag: string | null;
  sprite2d?: SpriteWire;
  mesh3d?: ReturnType<typeof serializeMesh3D>;
  point_light?: {
    color: [number, number, number, number];
    intensity: number;
    radius: number;
    shadows: boolean;
    shadow_depth_bias: number;
    shadow_normal_bias: number;
  };
  spot_light?: ReturnType<typeof serializeSpotLight>;
  scripts?: { component: string; props: Record<string, unknown> }[];
}

type WirePrefabNode = Omit<
  WireEntity,
  'id' | 'parent' | 'world_transform2d' | 'world_transform3d'
> & {
  parent_index: number | null;
};
interface WireBodyPose3D {
  id: number;
  position: [number, number, number];
  rotation: [number, number, number, number];
  linear_velocity: [number, number, number];
  angular_velocity: [number, number, number];
}

interface WirePhysicsEvent {
  kind: 'trigger_enter' | 'trigger_exit';
  first: number;
  second: number;
}

interface StepInputWire {
  phase: 'fixed_update' | 'physics' | 'update' | 'end_scene';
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
  collision_layers?: readonly string[];
  sound_paths?: string[];
  /** The current data of the entities that the scripts have not accepted, in tree order. */
  new_entities: WireEntity[];
  image_sizes?: ImageSizesWire;
  prefabs: Record<string, WirePrefabNode[]> | null;
  asset_states: AssetStateWire[];
  world_transforms: WireTransformUpdate[];
  world_t3d_flat?: Float64Array;
  local_transforms: WireTransformUpdate[];
  stale_tree: boolean;
  removed_ids: number[];
  parent_updates: { id: number; parent: number | null; parent_index: number | null }[];
  body_poses: WireBodyPose3D[];
  body_poses_flat?: Float64Array;
  physics_events?: WirePhysicsEvent[];
  interpolated_poses: WireInterpolatedPose3D[];
  interpolated_poses_flat?: Float64Array;
  rejected_spawns: number[];
  /** Entities previously known to scripts that are no longer alive in the Rust world. */
  dead_ids: number[];
  last_step_failed: boolean;
}

interface NativeStepOutput {
  t3dIds: Float64Array | null;
  t3dData: Float32Array | null;
  t2dIds: Float64Array | null;
  t2dData: Float32Array | null;
  cmds: OutCommand[];
}

interface OutCommand {
  op: string;
  [key: string]: unknown;
}

type SpawnCommand =
  | (OutCommand & { op: 'spawn'; local_id: number; parent: number | null })
  | (OutCommand & { op: 'spawn_prefab'; local_ids: number[]; parent: number | null; path: string });

function spawnIds(command: SpawnCommand): number[] {
  return command.op === 'spawn' ? [command.local_id] : command.local_ids;
}

type TreeCommand =
  | { op: 'despawn'; id: number }
  | { op: 'set_parent'; id: number; parent: number | null; keep_world: boolean }
  | { op: 'set_world_position'; id: number; position2d: [number, number] }
  | { op: 'set_world_position'; id: number; position3d: [number, number, number] };

function serializeEntity(e: RuntimeEntity, layers: readonly string[]): Record<string, unknown> {
  const { sprite2d, mesh3d, pointLight, spotLight } = e[engineData];
  const data: Record<string, unknown> = {};
  if (e.hasTransform2d) {
    data.transform2d = {
      x: e.transform2d.x,
      y: e.transform2d.y,
      rotation: e.transform2d.rotation,
      scale_x: e.transform2d.scaleX,
      scale_y: e.transform2d.scaleY,
      z: e.transform2d.z,
    };
  }
  if (sprite2d) data.sprite2d = spriteToWire(sprite2d);
  if (e.hasTransform3d) {
    data.transform3d = {
      x: e.transform3d.x,
      y: e.transform3d.y,
      z: e.transform3d.z,
      rotation: e.transform3d.rotation.toArray(),
      scale_x: e.transform3d.scaleX,
      scale_y: e.transform3d.scaleY,
      scale_z: e.transform3d.scaleZ,
    };
  }
  if (mesh3d) data.mesh3d = serializeMesh3D(mesh3d);
  if (pointLight) {
    data.point_light = {
      color: pointLight[rawColor].toArray(),
      intensity: pointLight.intensity,
      radius: pointLight.radius,
      shadows: pointLight.shadows,
      shadow_depth_bias: pointLight.shadowDepthBias,
      shadow_normal_bias: pointLight.shadowNormalBias,
    };
  }
  if (spotLight) {
    data.spot_light = serializeSpotLight(spotLight);
  }
  return { ...data, ...serializePhysicsData(e, layers) };
}

function serializeSpawn(e: RuntimeEntity, layers: readonly string[]): SpawnCommand {
  return {
    op: 'spawn',
    local_id: e.id,
    parent: e.parent?.id ?? null,
    name: e.name || null,
    tag: e.tag || null,
    ...serializeEntity(e, layers),
  };
}

function dispatchTrigger(
  entity: RuntimeEntity,
  other: RuntimeEntity,
  kind: WirePhysicsEvent['kind'],
  components: readonly Component[],
): void {
  for (const component of components) {
    if (!entity.isAlive) break;
    if (kind === 'trigger_enter') component.onTriggerEnter?.(other);
    else component.onTriggerExit?.(other);
  }
}

export class PhiRuntime implements EntityWorld, EngineOutputBus {
  private readonly registry = new Map<string, ComponentConstructor>();

  private readonly entities = new Map<number, RuntimeEntity>();

  private readonly byName = new Map<string, Set<RuntimeEntity>>();

  private readonly byTag = new Map<string, Set<RuntimeEntity>>();

  private readonly scriptedEntities = new Set<RuntimeEntity>();

  /** Rust sends entities again if a step fails. This prevents the scripts from adding one twice. */
  private lastAddedWorldId = 0;

  private readonly sharedValues = new Map<number, EntityValues>();

  private readonly watchedData = new Set<RuntimeEntity>();

  private dirtyT2d: RuntimeEntity[] = [];

  private dirtyT3d: RuntimeEntity[] = [];

  private pendingInitialSync: RuntimeEntity[] = [];

  private lastSentIds: number[] = [];

  private lastSentInitialSync: RuntimeEntity[] = [];

  private lastSentT2d: RuntimeEntity[] = [];

  private lastSentT3d: RuntimeEntity[] = [];

  private dirtyData: RuntimeEntity[] = [];

  private lastSentData: [RuntimeEntity, number][] = [];

  private hooksDirty = false;

  private unstartedHooks: [RuntimeEntity, Component][] = [];

  private fixedHooks: [RuntimeEntity, Component][] = [];

  private updateHooks: [RuntimeEntity, Component][] = [];

  private pendingCommands: OutCommand[] = [];

  private nativeT3dIds = new Float64Array(256);

  private nativeT3dData = new Float32Array(256 * 10);

  private nativeT2dIds = new Float64Array(256);

  private nativeT2dData = new Float32Array(256 * 6);

  private nativeT3dCount = 0;

  private nativeT2dCount = 0;

  private collisionLayers: readonly string[] = ['default'];

  private readonly destroyedDuringPhase = new Map<number, RuntimeEntity>();

  private pendingSpawns: SpawnCommand[] = [];

  private prefabs = new Map<string, WirePrefabNode[]>();

  private pendingTreeCommands: TreeCommand[] = [];

  private readonly destroying = new Set<RuntimeEntity>();

  private staleTree = false;

  private readonly deferredDestructions = new Set<RuntimeEntity>();

  private readonly acceptedLocalIds = new Set<number>();

  private readonly appliedParentUpdates = new Set<number>();

  private readonly appliedLocalTransforms = new Set<number>();

  private pendingImpulses: {
    op: 'apply_impulse';
    id: number;
    impulse: [number, number, number];
  }[] = [];

  private readonly interpolation = new InterpolationHistory();

  private readonly pendingInterpolationResets = new Set<number>();

  private nextLocalId = -1;

  private nextSoundId = 1;

  /** The components whose onStart() has run. It is weak, so removed components do not stay. */
  private readonly startedComponents = new WeakSet<Component>();

  private inFixedUpdate = false;

  constructor() {
    runtimePhysics.attach(this);
    runtimeAudio.attach(this);
    assetBridge.attach(this);
    runtimeCamera.attach(this);
    runtimeGame.attach(this);
    runtimeInput.attach(this);
    runtimePostProcess.attach(this);
    runtimeEnvironment.attach(this);
    runtimeScene.attach(this);
    runtimeSettings.attach(this);
  }

  register(components: Record<string, ComponentConstructor>): void {
    for (const [name, ctor] of Object.entries(components)) {
      this.registry.set(name, ctor);
    }
  }

  private indexEntity(entity: RuntimeEntity): void {
    if (entity.name) {
      let set = this.byName.get(entity.name);
      if (!set) {
        set = new Set();
        this.byName.set(entity.name, set);
      }
      set.add(entity);
    }
    if (entity.tag) {
      let set = this.byTag.get(entity.tag);
      if (!set) {
        set = new Set();
        this.byTag.set(entity.tag, set);
      }
      set.add(entity);
    }
  }

  private unindexEntity(entity: RuntimeEntity): void {
    if (entity.name) {
      const set = this.byName.get(entity.name);
      if (set) {
        set.delete(entity);
        if (set.size === 0) this.byName.delete(entity.name);
      }
    }
    if (entity.tag) {
      const set = this.byTag.get(entity.tag);
      if (set) {
        set.delete(entity);
        if (set.size === 0) this.byTag.delete(entity.tag);
      }
    }
    if (this.scriptedEntities.delete(entity)) {
      this.hooksDirty = true;
    }
    this.watchedData.delete(entity);
  }

  [updateEntityName](entity: RuntimeEntity, prev: string, next: string): void {
    if (prev) {
      const set = this.byName.get(prev);
      if (set) {
        set.delete(entity);
        if (set.size === 0) this.byName.delete(prev);
      }
    }
    if (next && this.entities.get(entity.id) === entity) {
      let set = this.byName.get(next);
      if (!set) {
        set = new Set();
        this.byName.set(next, set);
      }
      set.add(entity);
    }
  }

  [updateEntityTag](entity: RuntimeEntity, prev: string, next: string): void {
    if (prev) {
      const set = this.byTag.get(prev);
      if (set) {
        set.delete(entity);
        if (set.size === 0) this.byTag.delete(prev);
      }
    }
    if (next && this.entities.get(entity.id) === entity) {
      let set = this.byTag.get(next);
      if (!set) {
        set = new Set();
        this.byTag.set(next, set);
      }
      set.add(entity);
    }
  }

  [markTransform2dDirty](entity: RuntimeEntity): void {
    this.dirtyT2d.push(entity);
  }

  [markTransform3dDirty](entity: RuntimeEntity): void {
    this.dirtyT3d.push(entity);
  }

  [markDataDirty](entity: RuntimeEntity): void {
    this.dirtyData.push(entity);
  }

  [watchEntityData](entity: RuntimeEntity): void {
    this.watchedData.add(entity);
    if (!this.sharedValues.has(entity.id)) {
      const values = new EntityValues();
      values.updateData(entity, this.collisionLayers);
      this.sharedValues.set(entity.id, values);
    }
  }

  [onComponentAttached](entity: RuntimeEntity, comp: Component): void {
    this.scriptedEntities.add(entity);
    this.hooksDirty = true;
    if (!this.startedComponents.has(comp)) {
      this.unstartedHooks.push([entity, comp]);
    }
  }

  private rebuildHookLists(): void {
    const fixed: [RuntimeEntity, Component][] = [];
    const update: [RuntimeEntity, Component][] = [];
    for (const entity of this.scriptedEntities) {
      if (entity.isAlive) {
        for (const comp of entity.components) {
          if (comp.onFixedUpdate !== undefined) fixed.push([entity, comp]);
          if (comp.onUpdate !== undefined) update.push([entity, comp]);
        }
      }
    }
    this.fixedHooks = fixed;
    this.updateHooks = update;
    this.hooksDirty = false;
  }

  // --- SceneAccessor ---

  [componentName](type: ComponentConstructor): string {
    for (const [name, ctor] of this.registry) {
      if (ctor === type) return name;
    }
    return type.name;
  }

  spawn<const B extends EntityBlueprintInput>(blueprint: B & CheckedEntityBlueprint<B>): Entity {
    return this.spawnOne(prepareBlueprintTransforms(blueprint), blueprint.parent ?? null);
  }

  spawnPrefab(path: PrefabPath, options: PrefabSpawnOptions = {}): Entity {
    const nodes = this.prefabs.get(path);
    if (!nodes) {
      if (assetBridge.knowsPrefab(path)) {
        throw new Error(
          `spawnPrefab: the assets of prefab ${String(path)} are not ready. Call Assets.preload(['${String(path)}']) first.`,
        );
      }
      const example = this.prefabs.keys().next().value ?? 'prefabs/room.pfb';
      throw new Error(
        `spawnPrefab: the project has no prefab file ${String(path)}. Use a project prefab path, such as '${example}'.`,
      );
    }
    const parent = options.parent ?? null;
    this.requireSpawnParent(parent, 'spawnPrefab');
    const transforms = validatePrefabTransforms(options);
    const entities: RuntimeEntity[] = [];
    try {
      for (const node of nodes) {
        const id = this.nextLocalId;
        this.nextLocalId -= 1;
        const nodeParent = node.parent_index === null ? parent : entities[node.parent_index];
        const entity = this.addWorldEntity(
          {
            ...node,
            id,
            parent: nodeParent?.id ?? null,
            scripts: node.scripts?.map(({ component, props }) => ({
              component,
              props: JSON.parse(JSON.stringify(props)) as Record<string, unknown>,
            })),
          },
          true,
          'scene.spawnPrefab()',
          path,
        );
        entities.push(entity);
        entity[setEntityParent](nodeParent);
        if (nodeParent) setWorldTransforms(entity, {}, true);
        this.sharedValues.delete(id);
        this.pendingInitialSync.push(entity);
      }
      const [root] = entities;
      if (options.name !== undefined) root.name = options.name;
      if (options.tag !== undefined) root.tag = options.tag;
      applyPrefabTransforms(root, transforms);
      if (transforms.transform2d) root.hasTransform2d = true;
      if (transforms.transform3d) root.hasTransform3d = true;
      root.dirtyT2d = false;
      root.dirtyT3d = false;
      if (root.hasTransform3d) {
        root.syncedX = root.transform3d.x;
        root.syncedY = root.transform3d.y;
        root.syncedZ = root.transform3d.z;
      }
      const data = serializeEntity(root, this.collisionLayers);
      this.pendingSpawns.push({
        op: 'spawn_prefab',
        path,
        local_ids: entities.map((entity) => entity.id),
        parent: parent?.id ?? null,
        name: options.name,
        tag: options.tag,
        transform2d: transforms.transform2d && data.transform2d,
        transform3d: transforms.transform3d && data.transform3d,
      });
      return root;
    } catch (error) {
      for (const entity of entities.reverse()) {
        entity[setEntityParent](null);
        this.entities.delete(entity.id);
        this.unindexEntity(entity);
        this.sharedValues.delete(entity.id);
      }
      throw error;
    }
  }

  private requireSpawnParent(
    parent: Entity | null,
    call: string,
  ): asserts parent is RuntimeEntity | null {
    if (
      parent &&
      (!(parent instanceof RuntimeEntity) ||
        !parent.isAlive ||
        this.destroying.has(parent) ||
        this.deferredDestructions.has(parent) ||
        this.entities.get(parent.id) !== parent)
    ) {
      throw new Error(
        `${call}: the parent ${parent.id} does not exist or was despawned. Use a live parent, such as this.entity.`,
      );
    }
  }

  private spawnOne(prepared: PreparedBlueprint, parent: Entity | null): RuntimeEntity {
    const { blueprint, transform2d, transform3d } = prepared;
    this.requireSpawnParent(parent, 'spawn');
    validateCollisionLayers(
      blueprint.collider2d,
      'this.scene.spawn collider2d',
      this.collisionLayers,
    );
    validateCollisionLayers(
      blueprint.collider3d,
      'this.scene.spawn collider3d',
      this.collisionLayers,
    );
    if (blueprint.collider2d && blueprint.collider3d) {
      throw new RangeError(
        'this.scene.spawn accepts one collider, such as { collider3d: {} }. It got both collider2d and collider3d.',
      );
    }

    const id = this.nextLocalId;
    this.nextLocalId -= 1;
    const entity = new RuntimeEntity(id, blueprint.name ?? '', blueprint.tag ?? '', this);

    if (transform2d || blueprint.sprite2d || blueprint.collider2d) {
      if (transform2d) applyTransform2DValues(entity.transform2d, transform2d);
      entity.hasTransform2d = true;
    }
    if (blueprint.sprite2d) {
      entity[engineData].sprite2d = new Sprite2D(blueprint.sprite2d);
    }
    if (
      transform3d ||
      blueprint.mesh3d ||
      blueprint.pointLight ||
      blueprint.spotLight ||
      blueprint.collider3d
    ) {
      if (transform3d) applyTransform3DValues(entity.transform3d, transform3d);
      entity.hasTransform3d = true;
      entity.syncedX = entity.transform3d.x;
      entity.syncedY = entity.transform3d.y;
      entity.syncedZ = entity.transform3d.z;
    }
    if (blueprint.mesh3d) {
      entity[engineData].mesh3d = new Mesh3D(blueprint.mesh3d);
    }
    if (blueprint.pointLight) {
      entity[engineData].pointLight = new PointLight(
        blueprint.pointLight.color,
        blueprint.pointLight.intensity,
        blueprint.pointLight.radius,
      );
      entity[engineData].pointLight.shadows =
        blueprint.pointLight.shadows ?? entity[engineData].pointLight.shadows;
      entity[engineData].pointLight.shadowDepthBias =
        blueprint.pointLight.shadowDepthBias ?? entity[engineData].pointLight.shadowDepthBias;
      entity[engineData].pointLight.shadowNormalBias =
        blueprint.pointLight.shadowNormalBias ?? entity[engineData].pointLight.shadowNormalBias;
    }

    if (blueprint.spotLight) {
      entity[engineData].spotLight = new SpotLight(blueprint.spotLight);
    }

    spawnPhysicsData(entity, blueprint);

    if (blueprint.components) {
      for (const spec of blueprint.components) {
        entity[attachComponent](
          spec.type,
          this[componentName](spec.type),
          'scene.spawn()',
          spec.props,
        );
      }
    }

    this.entities.set(id, entity);
    this.indexEntity(entity);
    entity[setEntityParent](parent);
    if (parent) setWorldTransforms(entity, {}, true);
    entity.dirtyT2d = false;
    entity.dirtyT3d = false;
    this.pendingSpawns.push(serializeSpawn(entity, this.collisionLayers));
    for (const child of prepared.children) {
      this.spawnOne(child, entity);
    }
    return entity;
  }

  destroy(entity: RuntimeEntity): void {
    if (!entity.isAlive || this.destroying.has(entity) || this.deferredDestructions.has(entity))
      return;
    this.pendingTreeCommands.push({ op: 'despawn', id: entity.id });
    if (this.staleTree || this.pendingTreeCommands.some((command) => command.op === 'set_parent')) {
      this.deferredDestructions.add(entity);
      return;
    }
    const tree = new Set<RuntimeEntity>();
    const pending = [entity];
    while (pending.length) {
      const node = pending.pop();
      if (node && !tree.has(node) && node.isAlive) {
        tree.add(node);
        pending.push(...node.children);
      }
    }
    this.destroyEntities(tree);
  }

  [queueEntityParent](
    entity: RuntimeEntity,
    parent: RuntimeEntity | null,
    keepWorld: boolean,
  ): void {
    if (this.deferredDestructions.has(entity)) {
      throw new Error(
        `setParent: entity ${entity.id} does not exist or was despawned. Use a live entity, such as this.entity.`,
      );
    }
    if (parent && (this.destroying.has(parent) || this.deferredDestructions.has(parent))) {
      throw new Error(
        `setParent: the parent ${parent.id} does not exist or was despawned. Use a live parent or null.`,
      );
    }
    this.pendingTreeCommands.push({
      op: 'set_parent',
      id: entity.id,
      parent: parent?.id ?? null,
      keep_world: keepWorld,
    });
  }

  [queueEntityWorldPosition](
    id: number,
    position: [number, number] | [number, number, number],
  ): void {
    this.pendingTreeCommands.push(
      position.length === 2
        ? { op: 'set_world_position', id, position2d: position }
        : { op: 'set_world_position', id, position3d: position },
    );
  }

  private readonly resolveQueryEntity = (id: number): RuntimeEntity | undefined =>
    this.entities.get(id) ?? this.destroyedDuringPhase.get(id);

  intersectRay(
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions,
  ): RayHit | null {
    validateRayOptions(options, this.collisionLayers);
    return intersectRay(from, direction, maxDistance, options, this.resolveQueryEntity);
  }

  castShape(
    shape: ColliderShape3D,
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions,
  ): ShapeHit | null {
    validateRayOptions(options, this.collisionLayers, 'Physics.castShape');
    return castShape(shape, from, direction, maxDistance, options, this.resolveQueryEntity);
  }

  intersectShape(shape: ColliderShape3D, position: Vector3, options: RayOptions): Entity[] {
    validateRayOptions(options, this.collisionLayers, 'Physics.intersectShape');
    return intersectShape(shape, position, options, this.resolveQueryEntity);
  }

  moveCharacter(
    entity: Entity,
    velocity: Vector3,
    settings: Required<CharacterBodyOptions>,
  ): CharacterMovement {
    if (!this.inFixedUpdate) {
      throw new Error('CharacterBody3D.moveAndSlide works only in onFixedUpdate.');
    }
    return moveCharacter(
      entity,
      velocity,
      settings,
      (id) => this.entities.get(id) ?? this.destroyedDuringPhase.get(id),
    );
  }

  findByName(name: string): Entity | null {
    if (!name) {
      for (const e of this.entities.values()) {
        if (e.isAlive && e.name === '') return e;
      }
      return null;
    }
    const set = this.byName.get(name);
    if (!set) return null;
    for (const e of set) {
      if (e.isAlive) return e;
    }
    return null;
  }

  findByTag(tag: string): Entity[] {
    if (!tag) {
      const out: Entity[] = [];
      for (const e of this.entities.values()) {
        if (e.isAlive && e.tag === '') out.push(e);
      }
      return out;
    }
    const set = this.byTag.get(tag);
    if (!set) return [];
    const out: Entity[] = [];
    for (const e of set) {
      if (e.isAlive) out.push(e);
    }
    return out;
  }

  findAllWith<T extends Component>(ctor: ComponentClass<T>): T[] {
    const out: T[] = [];
    for (const e of this.scriptedEntities) {
      if (e.isAlive) {
        for (const c of e.components) {
          if (c instanceof ctor) {
            out.push(c);
            break;
          }
        }
      }
    }
    return out;
  }

  entityCount(): number {
    return this.entities.size;
  }

  // --- EngineOutputBus ---

  preloadAssets(paths: readonly string[]): void {
    this.pendingCommands.push({ op: 'preload', paths: [...paths] });
  }

  playSound(path: SoundPath, volume: number, looped: boolean): number {
    const id = this.nextSoundId;
    this.nextSoundId += 1;
    this.pendingCommands.push({ op: 'play_sound', id, path, volume, loop: looped });
    return id;
  }

  stopSound(id: number): void {
    this.pendingCommands.push({ op: 'stop_sound', id });
  }

  setCamera2D(x: number, y: number, halfHeight?: number): void {
    this.pendingCommands.push({ op: 'set_camera_2d', x, y, half_height: halfHeight ?? null });
  }

  setCamera3D(
    pos: [number, number, number],
    target: [number, number, number],
    fovDegrees?: number,
  ): void {
    this.pendingCommands.push({
      op: 'set_camera_3d',
      position: pos,
      target,
      fov_y_degrees: fovDegrees ?? null,
    });
  }

  setPostProcess(patch: PostProcessPatch): void {
    this.pendingCommands.push({
      op: 'set_post_process',
      bloom_intensity: patch.bloomIntensity ?? null,
      saturation: patch.saturation ?? null,
      exposure: patch.exposure ?? null,
      tonemap: patch.tonemap ?? null,
      vignette: patch.vignette ?? null,
    });
  }

  setEnvironment(patch: SkyLightPatch): void {
    this.pendingCommands.push({
      op: 'set_environment',
      patch: {
        sky_light_intensity: patch.skyLightIntensity ?? null,
        sky_light_rotation: patch.skyLightRotation ?? null,
      },
    });
  }

  setPaused(paused: boolean): void {
    this.pendingCommands.push({ op: 'set_paused', paused });
  }

  setCursor(mode: CursorMode, freeInMenus: boolean): void {
    this.pendingCommands.push({ op: 'set_cursor', mode, free_in_menus: freeInMenus });
  }

  setTextScale(scale: number): void {
    this.pendingCommands.push({ op: 'set_text_scale', scale });
  }

  quit(): void {
    this.pendingCommands.push({ op: 'quit' });
  }

  private canInterpolate(entity: RuntimeEntity | undefined): entity is RuntimeEntity {
    return this.interpolation.canInterpolate(entity, (id) =>
      this.pendingSpawns.some((command) => spawnIds(command).includes(id)),
    );
  }

  interpolatedPosition(id: number): Vector3 | null {
    const entity = this.entities.get(id);
    if (!this.canInterpolate(entity)) return null;
    if (!this.interpolation.enabled) {
      // A script edit made in this phase takes precedence over the incoming world position.
      const t = entity.transform3d;
      if (
        !entity.hasTransform3d ||
        t.x !== entity.syncedX ||
        t.y !== entity.syncedY ||
        t.z !== entity.syncedZ
      ) {
        return t.position;
      }
      return this.interpolation.position(id, 1) ?? t.position;
    }
    return (
      this.interpolation.position(id, runtimeTime.fixedFraction) ?? entity.transform3d.position
    );
  }

  resetPhysicsInterpolation(id: number): void {
    const entity = this.entities.get(id);
    if (!this.canInterpolate(entity)) {
      throw new RangeError(
        `Physics.resetPhysicsInterpolation needs a moving root 3D body, such as a dynamic crate. It got entity ${id}.`,
      );
    }
    this.interpolation.reset(id, entity.transform3d.position);
    this.pendingInterpolationResets.add(id);
  }

  applyImpulse(id: number, impulse: [number, number, number]): void {
    const entity = this.entities.get(id);
    if (!entity || (!entity.hasTransform3d && !entity[engineData].collider3d)) {
      throw new RangeError(
        'Physics.applyImpulse needs a 3D entity, such as one with transform3d. ' +
          `It got entity ${id} with no 3D transform or collider.`,
      );
    }
    this.pendingImpulses.push({ op: 'apply_impulse', id, impulse });
  }

  changeScene(path: string): void {
    this.pendingCommands.push({ op: 'change_scene', path });
  }

  setShadowMarkers(id: number, patch: ShadowMarkerPatch): void {
    this.pendingCommands.push({
      op: 'set_shadow_markers',
      id,
      patch: {
        not_shadow_caster: patch.notShadowCaster,
        not_shadow_receiver: patch.notShadowReceiver,
      },
    });
  }

  log(message: string): void {
    this.pendingCommands.push({ op: 'log', message: String(message) });
  }

  // --- Host Bridge Execution ---

  private addNewEntities(newEntities: WireEntity[], attachScripts = true): void {
    // Creation advances an ID counter. Tree order can change before a retry.
    const byId = [...newEntities].sort((a, b) => a.id - b.id);
    for (const entity of byId) {
      if (entity.id > this.lastAddedWorldId) {
        this.addWorldEntity(entity, attachScripts);
        this.lastAddedWorldId = entity.id;
      }
    }
    // Remove earlier links before restoring the child order from this step.
    for (const { id } of newEntities) {
      this.entities.get(id)?.[setEntityParent](null);
    }
    for (const { id, parent, world_transform2d: twoD, world_transform3d: threeD } of newEntities) {
      const entity = this.entities.get(id);
      if (entity) {
        if (parent !== null) {
          entity[setEntityParent](this.entities.get(parent) ?? null);
        }
        setWorldTransforms(entity, { transform2d: twoD, transform3d: threeD }, parent !== null);
      }
    }
  }

  private applyBodyPosesFlat(flat: Float64Array): void {
    for (let i = 0; i < flat.length; i += 14) {
      const entity = this.entities.get(flat[i]);
      if (entity) {
        const px = flat[i + 1];
        const py = flat[i + 2];
        const pz = flat[i + 3];
        entity.hasTransform3d = true;
        entity.transform3d[setRawTransform3d](
          px,
          py,
          pz,
          new Quaternion(flat[i + 4], flat[i + 5], flat[i + 6], flat[i + 7]),
        );
        entity.syncedX = px;
        entity.syncedY = py;
        entity.syncedZ = pz;
        const { body } = entity[engineData];
        if (body) {
          body[physicsVelocity](
            new Vector3(flat[i + 8], flat[i + 9], flat[i + 10]),
            new Vector3(flat[i + 11], flat[i + 12], flat[i + 13]),
          );
        }
      }
    }
  }

  private applyBodyPoses(poses: WireBodyPose3D[]): void {
    for (let i = 0; i < poses.length; i += 1) {
      const pose = poses[i];
      const entity = this.entities.get(pose.id);
      if (entity) {
        const [px, py, pz] = pose.position;
        const rot = pose.rotation;
        const lv = pose.linear_velocity;
        const av = pose.angular_velocity;
        entity.hasTransform3d = true;
        entity.transform3d[setRawTransform3d](
          px,
          py,
          pz,
          new Quaternion(rot[0], rot[1], rot[2], rot[3]),
        );
        entity.syncedX = px;
        entity.syncedY = py;
        entity.syncedZ = pz;
        entity[engineData].body?.[physicsVelocity](
          new Vector3(lv[0], lv[1], lv[2]),
          new Vector3(av[0], av[1], av[2]),
        );
      }
    }
  }

  private syncPhaseTransforms(payload: StepInputWire): void {
    if (payload.parent_updates.length > 0) {
      const parentUpdates = payload.parent_updates.filter(
        ({ id }) => !this.appliedParentUpdates.has(id),
      );
      for (const { id } of parentUpdates) this.entities.get(id)?.[setEntityParent](null);
      for (const update of parentUpdates) {
        const entity = this.entities.get(update.id);
        if (entity) {
          const parent = update.parent === null ? null : (this.entities.get(update.parent) ?? null);
          entity[setEntityParent](parent, update.parent_index ?? undefined);
          this.appliedParentUpdates.add(update.id);
        }
      }
    }
    const worldFlat = payload.world_t3d_flat;
    if (worldFlat) {
      for (let i = 0; i < worldFlat.length; i += 12) {
        const entity = this.entities.get(worldFlat[i]);
        if (entity) {
          const useLocal = worldFlat[i + 1] !== 0;
          entity[setEntityWorld3dFlat](
            !useLocal || entity.parent !== null,
            worldFlat[i + 2],
            worldFlat[i + 3],
            worldFlat[i + 4],
            worldFlat[i + 5],
            worldFlat[i + 6],
            worldFlat[i + 7],
            worldFlat[i + 8],
            worldFlat[i + 9],
            worldFlat[i + 10],
            worldFlat[i + 11],
          );
        }
      }
    }
    const worldUpdates = payload.world_transforms;
    for (let i = 0; i < worldUpdates.length; i += 1) {
      const update = worldUpdates[i];
      const entity = this.entities.get(update.id);
      if (entity) setWorldTransforms(entity, update, !update.use_local || entity.parent !== null);
    }
    const localUpdates = payload.local_transforms;
    for (let i = 0; i < localUpdates.length; i += 1) {
      const update = localUpdates[i];
      const entity = this.entities.get(update.id);
      // Replaying an acknowledgment could erase a local edit made before a script threw.
      if (entity && !this.appliedLocalTransforms.has(update.id)) {
        setLocalTransforms(entity, update);
        if (update.transform3d) {
          entity.syncedX = update.transform3d.x;
          entity.syncedY = update.transform3d.y;
          entity.syncedZ = update.transform3d.z;
        }
        this.appliedLocalTransforms.add(update.id);
      }
    }
  }

  private restorePendingParents(excluded?: ReadonlySet<number>): void {
    for (const command of this.pendingTreeCommands) {
      if (
        command.op === 'set_parent' &&
        (command.parent === null || !excluded?.has(command.parent))
      ) {
        const entity = this.entities.get(command.id);
        const parent = command.parent === null ? null : this.entities.get(command.parent);
        if (entity && parent !== undefined) entity[setEntityParent](parent);
      }
    }
  }

  private restorePendingSpawnParents(): void {
    // Original spawn commands make a forest, regardless of optimistic parent changes.
    for (const command of this.pendingSpawns) {
      for (const id of spawnIds(command)) this.entities.get(id)?.[setEntityParent](null);
    }
    for (const command of this.pendingSpawns) {
      const parent = command.parent === null ? null : (this.entities.get(command.parent) ?? null);
      if (command.op === 'spawn') {
        this.entities.get(command.local_id)?.[setEntityParent](parent);
      } else {
        const nodes = this.prefabs.get(command.path);
        if (!nodes)
          throw new Error(`The pending prefab ${command.path} is not in the project library.`);
        nodes.forEach((node, index) => {
          const nodeParent =
            node.parent_index === null
              ? parent
              : (this.entities.get(command.local_ids[node.parent_index]) ?? null);
          this.entities.get(command.local_ids[index])?.[setEntityParent](nodeParent);
        });
      }
    }
  }

  private addWorldEntity(
    we: WireEntity,
    attachScripts = true,
    call: ComponentPropsCall = 'scene load',
    source?: string,
  ): RuntimeEntity {
    const entity = new RuntimeEntity(we.id, we.name ?? '', we.tag ?? '', this);
    setLocalTransforms(entity, we);
    entity.hasTransform2d = Boolean(we.transform2d);
    entity.hasTransform3d = Boolean(we.transform3d);
    if (we.transform3d) {
      entity.syncedX = we.transform3d.x;
      entity.syncedY = we.transform3d.y;
      entity.syncedZ = we.transform3d.z;
    }
    if (we.sprite2d) entity[engineData].sprite2d = spriteFromWire(we.sprite2d);
    if (we.mesh3d) entity[engineData].mesh3d = deserializeMesh3D(we.mesh3d);
    if (we.point_light) {
      const pc = we.point_light.color;
      entity[engineData].pointLight = new PointLight(
        new Color(pc[0], pc[1], pc[2], pc[3]),
        we.point_light.intensity,
        we.point_light.radius,
      );
      entity[engineData].pointLight.shadows = we.point_light.shadows;
      entity[engineData].pointLight.shadowDepthBias = we.point_light.shadow_depth_bias;
      entity[engineData].pointLight.shadowNormalBias = we.point_light.shadow_normal_bias;
    }
    if (we.spot_light) {
      const {
        color,
        intensity,
        range,
        inner_angle: innerAngle,
        outer_angle: outerAngle,
        shadows,
        shadow_depth_bias: shadowDepthBias,
        shadow_normal_bias: shadowNormalBias,
      } = we.spot_light;
      entity[engineData].spotLight = new SpotLight({
        color: new Color(color[0], color[1], color[2], color[3]),
        intensity,
        range,
        // Rust's f32 pi/2 rounds above the JavaScript limit.
        innerAngle: Math.min(innerAngle, Math.PI / 2),
        outerAngle: Math.min(outerAngle, Math.PI / 2),
        shadows,
        shadowDepthBias,
        shadowNormalBias,
      });
    }
    hydratePhysicsData(entity, we);
    this.entities.set(we.id, entity);
    this.indexEntity(entity);
    if (attachScripts && we.scripts) {
      for (const s of we.scripts) {
        const ctor = this.registry.get(s.component);
        if (ctor) {
          entity[attachComponent](ctor, s.component, call, s.props, source);
        } else {
          this.log(`Warning: component '${s.component}' is not registered`);
        }
      }
    }
    return entity;
  }

  private destroyEntities(entities: Set<RuntimeEntity>, removedIds: number[] = []): void {
    const pending = [...entities].filter(
      (entity) => !entity.parent || !entities.has(entity.parent),
    );
    const order: RuntimeEntity[] = [];
    while (pending.length) {
      const entity = pending.pop();
      if (entity) {
        order.push(entity);
        pending.push(...entity.children.filter((child) => entities.has(child)));
      }
    }
    const confirmed = removedIds
      .map((id) => this.entities.get(id))
      .filter((entity): entity is RuntimeEntity => entity !== undefined && entities.has(entity));
    const confirmedSet = new Set(confirmed);
    const destructionOrder = [
      ...confirmed,
      ...order.reverse().filter((entity) => !confirmedSet.has(entity)),
    ];
    for (const entity of destructionOrder) this.destroying.add(entity);
    const errors: unknown[] = [];
    for (const entity of destructionOrder) {
      try {
        if (entity.isAlive) {
          for (const message of entity[markEntityDestroyed]()) {
            this.pendingCommands.push({ op: 'lifecycle_error', message });
          }
        }
      } catch (error) {
        errors.push(error);
      } finally {
        this.destroyedDuringPhase.set(entity.id, entity);
        this.entities.delete(entity.id);
        this.unindexEntity(entity);
        this.sharedValues.delete(entity.id);
        this.acceptedLocalIds.delete(entity.id);
        this.deferredDestructions.delete(entity);
        this.destroying.delete(entity);
      }
    }
    if (errors.length > 0) throw errors[0];
  }

  private removeRejectedSpawns(ids: number[]): void {
    for (const id of ids) {
      const entity = this.entities.get(id);
      this.entities.delete(id);
      if (entity) this.unindexEntity(entity);
      this.sharedValues.delete(id);
      if (entity?.isAlive) {
        for (const message of entity[markEntityDestroyed]()) {
          this.pendingCommands.push({ op: 'lifecycle_error', message });
        }
      }
    }
  }

  /** Removes the entities that another tool removed from the world. */
  private removeMissingEntities(deadIds: number[], removedIds: number[]): void {
    if (deadIds.length === 0 && removedIds.length === 0) return;
    const deadSet = new Set<number>(deadIds);
    for (let i = 0; i < removedIds.length; i += 1) deadSet.add(removedIds[i]);
    const missing = new Set<RuntimeEntity>();
    for (const id of deadSet) {
      const entity = this.entities.get(id);
      if (entity && (entity.id > 0 || this.acceptedLocalIds.has(entity.id))) {
        missing.add(entity);
      }
    }
    if (!missing.size) return;
    const pendingIds = new Set(this.pendingSpawns.flatMap(spawnIds));
    const pending = [...missing];
    while (pending.length) {
      const entity = pending.pop();
      if (entity) {
        for (const child of entity.children) {
          const deadInRust =
            deadSet.has(child.id) || (child.id < 0 && !this.acceptedLocalIds.has(child.id));
          if (deadInRust && !pendingIds.has(child.id) && !missing.has(child)) {
            missing.add(child);
            pending.push(child);
          }
        }
      }
    }
    const ids = new Set([...missing].map((entity) => entity.id));
    this.pendingSpawns = this.pendingSpawns.filter((command) => {
      if (command.parent === null || !ids.has(command.parent)) return true;
      // Cancel the original spawn, not the tree that a failed step moved optimistically.
      for (const id of spawnIds(command)) {
        ids.add(id);
        const entity = this.entities.get(id);
        if (entity) missing.add(entity);
      }
      return false;
    });
    // A refused request for a live entity must reach Rust so it can return the actual parent.
    this.pendingTreeCommands = this.pendingTreeCommands.filter(
      (command) =>
        !ids.has(command.id) &&
        !(
          command.op === 'set_parent' &&
          pendingIds.has(command.id) &&
          command.parent !== null &&
          ids.has(command.parent)
        ),
    );
    this.restorePendingSpawnParents();
    this.restorePendingParents(ids);
    this.destroyEntities(missing, removedIds);
  }

  private endScene(): void {
    try {
      this.destroyEntities(new Set(this.entities.values()));
    } finally {
      this.entities.clear();
      this.byName.clear();
      this.byTag.clear();
      this.scriptedEntities.clear();
      this.watchedData.clear();
      this.dirtyT2d = [];
      this.dirtyT3d = [];
      this.dirtyData = [];
      this.pendingInitialSync = [];
      this.lastSentT2d = [];
      this.lastSentT3d = [];
      this.lastSentData = [];
      this.lastSentInitialSync = [];
      this.unstartedHooks = [];
      this.fixedHooks = [];
      this.updateHooks = [];
      this.hooksDirty = false;
      this.sharedValues.clear();
      this.pendingSpawns = [];
      this.pendingTreeCommands = [];
      this.acceptedLocalIds.clear();
      this.prefabs.clear();
      this.deferredDestructions.clear();
      interfaceBridge.clear();
    }
  }

  /* eslint-disable no-bitwise */
  private serializeEntityMask(e: RuntimeEntity, mask: number): OutCommand {
    const cmd: OutCommand = { op: 'sync_entity', id: e.id };
    const { sprite2d, mesh3d, pointLight, spotLight } = e[engineData];
    if ((mask & DATA_SPRITE) !== 0 && sprite2d) cmd.sprite2d = spriteToWire(sprite2d);
    if ((mask & DATA_MESH) !== 0 && mesh3d) cmd.mesh3d = serializeMesh3D(mesh3d);
    if ((mask & DATA_POINT) !== 0 && pointLight) {
      cmd.point_light = {
        color: pointLight[rawColor].toArray(),
        intensity: pointLight.intensity,
        radius: pointLight.radius,
        shadows: pointLight.shadows,
        shadow_depth_bias: pointLight.shadowDepthBias,
        shadow_normal_bias: pointLight.shadowNormalBias,
      };
    }
    if ((mask & DATA_SPOT) !== 0 && spotLight) {
      cmd.spot_light = serializeSpotLight(spotLight);
    }
    if ((mask & DATA_PHYSICS) !== 0) {
      Object.assign(cmd, serializePhysicsData(e, this.collisionLayers));
    }
    return cmd;
  }
  /* eslint-enable no-bitwise */

  /** Sends each entity that a script changed. */
  private flushEntityStateUpdates(nativeMode: boolean): void {
    this.nativeT3dCount = 0;
    this.nativeT2dCount = 0;

    // 0. One-shot full sync for newly spawned prefab trees on their spawn step.
    if (this.pendingInitialSync.length > 0) {
      const initial = this.pendingInitialSync;
      this.pendingInitialSync = [];
      for (let i = 0; i < initial.length; i += 1) {
        const e = initial[i];
        if (e.isAlive) {
          e.dirtyT2d = false;
          e.dirtyT3d = false;
          e.dirtyDataMask = 0;
          e.transform2d[clearTransformDirty]();
          e.transform3d[clearTransformDirty]();
          this.lastSentInitialSync.push(e);
          this.pendingCommands.push({
            op: 'sync_entity',
            id: e.id,
            ...serializeEntity(e, this.collisionLayers),
          });
        }
      }
    }

    // 1. Batched 3D transforms (dirty-tracked)
    if (this.dirtyT3d.length > 0) {
      const queue = this.dirtyT3d;
      this.dirtyT3d = [];
      if (nativeMode) {
        if (queue.length > this.nativeT3dIds.length) {
          const cap = Math.max(queue.length, this.nativeT3dIds.length * 2);
          this.nativeT3dIds = new Float64Array(cap);
          this.nativeT3dData = new Float32Array(cap * 10);
        }
        const idsBuf = this.nativeT3dIds;
        const dataBuf = this.nativeT3dData;
        let count = 0;
        for (let i = 0; i < queue.length; i += 1) {
          const e = queue[i];
          e.dirtyT3d = false;
          if (!e.isAlive || !e.hasTransform3d) {
            e.transform3d[clearTransformDirty]();
          } else if (e.transform3d[packTransform3d](idsBuf, dataBuf, count, e.id, e)) {
            count += 1;
            this.lastSentT3d.push(e);
          } else {
            e.dirtyT3d = true;
            this.dirtyT3d.push(e);
            this.lastSentIds.push(e.id);
            this.pendingCommands.push({
              op: 'sync_entity',
              id: e.id,
              ...serializeEntity(e, this.collisionLayers),
            });
          }
        }
        this.nativeT3dCount = count;
      } else {
        const ids: number[] = [];
        const data: number[] = [];
        for (let i = 0; i < queue.length; i += 1) {
          const e = queue[i];
          e.dirtyT3d = false;
          e.transform3d[clearTransformDirty]();
          if (e.isAlive && e.hasTransform3d) {
            const t = e.transform3d;
            const r = t.rotation;
            const { x, y, z, scaleX, scaleY, scaleZ } = t;
            if (
              Number.isFinite(x) &&
              Number.isFinite(y) &&
              Number.isFinite(z) &&
              Number.isFinite(scaleX) &&
              Number.isFinite(scaleY) &&
              Number.isFinite(scaleZ)
            ) {
              ids.push(e.id);
              data.push(x, y, z, r.x, r.y, r.z, r.w, scaleX, scaleY, scaleZ);
              e.syncedX = x;
              e.syncedY = y;
              e.syncedZ = z;
              this.lastSentT3d.push(e);
            } else {
              e.dirtyT3d = true;
              this.dirtyT3d.push(e);
              this.lastSentIds.push(e.id);
              this.pendingCommands.push({
                op: 'sync_entity',
                id: e.id,
                ...serializeEntity(e, this.collisionLayers),
              });
            }
          }
        }
        if (ids.length > 0) {
          this.pendingCommands.push({ op: 'sync_t3d_batch', ids, data });
        }
      }
    }

    // 2. Batched 2D transforms (dirty-tracked)
    if (this.dirtyT2d.length > 0) {
      const queue = this.dirtyT2d;
      this.dirtyT2d = [];
      if (nativeMode) {
        if (queue.length > this.nativeT2dIds.length) {
          const cap = Math.max(queue.length, this.nativeT2dIds.length * 2);
          this.nativeT2dIds = new Float64Array(cap);
          this.nativeT2dData = new Float32Array(cap * 6);
        }
        const idsBuf = this.nativeT2dIds;
        const dataBuf = this.nativeT2dData;
        let count = 0;
        for (let i = 0; i < queue.length; i += 1) {
          const e = queue[i];
          e.dirtyT2d = false;
          if (!e.isAlive || !e.hasTransform2d) {
            e.transform2d[clearTransformDirty]();
          } else if (e.transform2d[packTransform2d](idsBuf, dataBuf, count, e.id)) {
            count += 1;
            this.lastSentT2d.push(e);
          } else {
            e.dirtyT2d = true;
            this.dirtyT2d.push(e);
            this.lastSentIds.push(e.id);
            this.pendingCommands.push({
              op: 'sync_entity',
              id: e.id,
              ...serializeEntity(e, this.collisionLayers),
            });
          }
        }
        this.nativeT2dCount = count;
      } else {
        const ids: number[] = [];
        const data: number[] = [];
        for (let i = 0; i < queue.length; i += 1) {
          const e = queue[i];
          e.dirtyT2d = false;
          e.transform2d[clearTransformDirty]();
          if (e.isAlive && e.hasTransform2d) {
            const t = e.transform2d;
            const { x, y, rotation, scaleX, scaleY, z } = t;
            if (
              Number.isFinite(x) &&
              Number.isFinite(y) &&
              Number.isFinite(rotation) &&
              Number.isFinite(scaleX) &&
              Number.isFinite(scaleY) &&
              Number.isFinite(z)
            ) {
              ids.push(e.id);
              data.push(x, y, rotation, scaleX, scaleY, z);
              this.lastSentT2d.push(e);
            } else {
              e.dirtyT2d = true;
              this.dirtyT2d.push(e);
              this.lastSentIds.push(e.id);
              this.pendingCommands.push({
                op: 'sync_entity',
                id: e.id,
                ...serializeEntity(e, this.collisionLayers),
              });
            }
          }
        }
        if (ids.length > 0) {
          this.pendingCommands.push({ op: 'sync_t2d_batch', ids, data });
        }
      }
    }

    // 3a. Dirty-tracked visual engine data (Sprite2D / Mesh3D / PointLight / SpotLight)
    if (this.dirtyData.length > 0) {
      const queue = this.dirtyData;
      this.dirtyData = [];
      for (let i = 0; i < queue.length; i += 1) {
        const e = queue[i];
        let mask = e.dirtyDataMask;
        e.dirtyDataMask = 0;
        if (e.isAlive && mask !== 0) {
          if (e.dataWatched) {
            let values = this.sharedValues.get(e.id);
            if (!values) {
              values = new EntityValues();
              this.sharedValues.set(e.id, values);
            }
            // eslint-disable-next-line no-bitwise
            mask |= values.updateDataMask(e, this.collisionLayers);
            this.lastSentIds.push(e.id);
          }
          this.lastSentData.push([e, mask]);
          this.pendingCommands.push(this.serializeEntityMask(e, mask));
        }
      }
    }

    // 3b. Watched engine data (only entities with in-place Color reads or physics data accessed)
    if (this.watchedData.size > 0) {
      for (const e of this.watchedData) {
        if (e.isAlive) {
          let values = this.sharedValues.get(e.id);
          if (!values) {
            values = new EntityValues();
            this.sharedValues.set(e.id, values);
          }
          const mask = values.updateDataMask(e, this.collisionLayers);
          if (mask !== 0) {
            this.lastSentIds.push(e.id);
            this.pendingCommands.push(this.serializeEntityMask(e, mask));
          }
        }
      }
    }
  }

  /** Makes the scripts send the changes from the last step again. */
  private forgetLastSentValues(): void {
    for (let i = 0; i < this.lastSentIds.length; i += 1) {
      this.sharedValues.delete(this.lastSentIds[i]);
    }
    for (let i = 0; i < this.lastSentData.length; i += 1) {
      const [e, mask] = this.lastSentData[i];
      if (e.isAlive) e[markDataDirty](mask);
    }
    for (let i = 0; i < this.lastSentInitialSync.length; i += 1) {
      const e = this.lastSentInitialSync[i];
      if (e.isAlive) this.pendingInitialSync.push(e);
    }
    for (let i = 0; i < this.lastSentT2d.length; i += 1) {
      const e = this.lastSentT2d[i];
      if (e.isAlive && e.hasTransform2d && !e.dirtyT2d) {
        e.dirtyT2d = true;
        this.dirtyT2d.push(e);
      }
    }
    for (let i = 0; i < this.lastSentT3d.length; i += 1) {
      const e = this.lastSentT3d[i];
      if (e.isAlive && e.hasTransform3d && !e.dirtyT3d) {
        e.dirtyT3d = true;
        this.dirtyT3d.push(e);
      }
    }
  }

  /** Finds out if an entity's non-transform engine data changed since the last call. */
  private hasDataChanged(e: RuntimeEntity): boolean {
    let values = this.sharedValues.get(e.id);
    if (!values) {
      values = new EntityValues();
      this.sharedValues.set(e.id, values);
    }
    return values.updateData(e, this.collisionLayers);
  }

  private dispatchPhysicsEvents(
    events: WirePhysicsEvent[],
    active: ReadonlyMap<RuntimeEntity, readonly Component[]>,
  ): void {
    for (const event of events) {
      const first = this.entities.get(event.first);
      const second = this.entities.get(event.second);
      if (first?.isAlive && second?.isAlive) {
        dispatchTrigger(first, second, event.kind, active.get(first) ?? []);
        dispatchTrigger(second, first, event.kind, active.get(second) ?? []);
      }
    }
  }

  /** Called by phi_script in each active script phase (JSON wire path). */
  step(payloadJson: string): string {
    this.pendingCommands = [];
    try {
      return this.runPhaseJson(payloadJson);
    } catch (error) {
      throw this.attachCleanupErrors(error);
    }
  }

  /** Called by QuickJsHost directly with a native JS payload (zero JSON). */
  stepNative(payload: unknown): NativeStepOutput {
    this.pendingCommands = [];
    try {
      return this.runPhaseNative(payload as StepInputWire);
    } catch (error) {
      throw this.attachCleanupErrors(error);
    }
  }

  private attachCleanupErrors(error: unknown): unknown {
    const reports = this.pendingCommands.flatMap((command) =>
      command.op === 'lifecycle_error' && typeof command.message === 'string'
        ? [command.message]
        : [],
    );
    if (!reports.length) return error;
    return withCleanupErrors(error, reports);
  }

  private runPhaseJson(payloadJson: string): string {
    const g = globalThis as {
      __phiProfile?: boolean;
      __phiNowUs?: () => number;
      __phiReportTimings?: (
        p: number,
        s: number,
        a: number,
        h: number,
        f: number,
        st: number,
      ) => void;
    };
    const now = g.__phiProfile ? g.__phiNowUs : undefined;
    const t0 = now ? now() : 0;
    const payload = JSON.parse(payloadJson) as StepInputWire;
    const t1 = now ? now() : 0;
    const ended = this.executePhase(payload, false, now, t1);
    if (ended) return JSON.stringify(this.pendingCommands);
    const t5 = now ? now() : 0;
    const out = JSON.stringify(this.pendingCommands);
    if (now) {
      const t6 = now();
      g.__phiReportTimings?.(
        t1 - t0,
        this.lastSyncUs,
        this.lastActiveUs,
        this.lastHooksUs,
        this.lastFlushUs,
        t6 - t5,
      );
    }
    return out;
  }

  private runPhaseNative(payload: StepInputWire): NativeStepOutput {
    const g = globalThis as {
      __phiProfile?: boolean;
      __phiNowUs?: () => number;
      __phiReportTimings?: (
        p: number,
        s: number,
        a: number,
        h: number,
        f: number,
        st: number,
      ) => void;
    };
    const now = g.__phiProfile ? g.__phiNowUs : undefined;
    const t1 = now ? now() : 0;
    const ended = this.executePhase(payload, true, now, t1);
    if (ended) {
      return {
        t3dIds: null,
        t3dData: null,
        t2dIds: null,
        t2dData: null,
        cmds: this.pendingCommands,
      };
    }
    const t5 = now ? now() : 0;
    const out: NativeStepOutput = {
      t3dIds: this.nativeT3dCount > 0 ? this.nativeT3dIds.subarray(0, this.nativeT3dCount) : null,
      t3dData:
        this.nativeT3dCount > 0 ? this.nativeT3dData.subarray(0, this.nativeT3dCount * 10) : null,
      t2dIds: this.nativeT2dCount > 0 ? this.nativeT2dIds.subarray(0, this.nativeT2dCount) : null,
      t2dData:
        this.nativeT2dCount > 0 ? this.nativeT2dData.subarray(0, this.nativeT2dCount * 6) : null,
      cmds: this.pendingCommands,
    };
    if (now) {
      const t6 = now();
      g.__phiReportTimings?.(
        0,
        this.lastSyncUs,
        this.lastActiveUs,
        this.lastHooksUs,
        this.lastFlushUs,
        t6 - t5,
      );
    }
    return out;
  }

  private lastSyncUs = 0;

  private lastActiveUs = 0;

  private lastHooksUs = 0;

  private lastFlushUs = 0;

  private executePhase(
    payload: StepInputWire,
    nativeMode: boolean,
    now: (() => number) | undefined,
    t1: number,
  ): boolean {
    if (payload.image_sizes !== undefined) syncImageSizes(payload.image_sizes);
    if (payload.asset_states.length > 0) assetBridge.sync(payload.asset_states);
    if (payload.sound_paths) runtimeAudio.syncPaths(payload.sound_paths);
    this.pendingImpulses = [];
    this.pendingInterpolationResets.clear();
    if (payload.interpolated_poses_flat) {
      this.interpolation.syncFlat(payload.interpolated_poses_flat, payload.interpolation_enabled);
    } else {
      this.interpolation.sync(payload.interpolated_poses, payload.interpolation_enabled);
    }
    if (payload.collision_layers !== undefined) this.collisionLayers = payload.collision_layers;
    if (this.destroyedDuringPhase.size > 0) {
      if (!payload.last_step_failed) {
        this.destroyedDuringPhase.clear();
      } else {
        for (const id of payload.dead_ids) this.destroyedDuringPhase.delete(id);
        for (const id of payload.removed_ids) this.destroyedDuringPhase.delete(id);
        for (const id of this.destroyedDuringPhase.keys()) {
          if (id < 0 && !this.acceptedLocalIds.has(id)) this.destroyedDuringPhase.delete(id);
        }
      }
    }
    runtimeTime.sync(
      payload.elapsed,
      payload.dt,
      payload.fixed_dt,
      payload.frame,
      payload.fixed_fraction,
    );
    runtimeGame.sync(payload.pause_reason, payload.can_quit);
    runtimeInput.sync(payload.input, payload.phase === 'fixed_update');
    interfaceBridge.sync(payload.viewport);
    runtimeSettings.sync(payload.viewport.text_scale);
    interfaceBridge.begin(payload.last_step_failed);
    if (payload.last_step_failed) this.forgetLastSentValues();
    else {
      this.appliedLocalTransforms.clear();
      this.appliedParentUpdates.clear();
      for (const command of this.pendingSpawns) {
        for (const id of spawnIds(command)) {
          if (this.entities.has(id)) this.acceptedLocalIds.add(id);
        }
      }
      this.deferredDestructions.clear();
      this.pendingSpawns = [];
      this.pendingTreeCommands = [];
    }
    // A script error can end this step before the flush, so clear the list here.
    this.lastSentIds = [];
    this.lastSentT2d = [];
    this.lastSentT3d = [];
    this.lastSentData = [];
    this.lastSentInitialSync = [];
    if (payload.phase === 'end_scene') {
      // The last query snapshot can include new colliders. Give them identities, not scripts.
      this.addNewEntities(payload.new_entities, false);
      this.endScene();
      this.destroyedDuringPhase.clear();
      return true;
    }
    if (payload.prefabs) this.prefabs = new Map(Object.entries(payload.prefabs));
    this.staleTree = payload.stale_tree;
    if (payload.rejected_spawns.length > 0) this.removeRejectedSpawns(payload.rejected_spawns);
    if (payload.new_entities.length > 0) this.addNewEntities(payload.new_entities);
    this.syncPhaseTransforms(payload);
    if (payload.last_step_failed) this.restorePendingParents();
    try {
      this.removeMissingEntities(payload.dead_ids, payload.removed_ids);
    } finally {
      // A removed parent's onDestroy still reads the snapshot until the runtime unlinks the child.
      for (let i = 0; i < payload.world_transforms.length; i += 1) {
        const update = payload.world_transforms[i];
        if (update.use_local) {
          const entity = this.entities.get(update.id);
          if (entity) setWorldTransforms(entity, {}, false);
        }
      }
      if (payload.world_t3d_flat) {
        const wf = payload.world_t3d_flat;
        for (let i = 0; i < wf.length; i += 12) {
          if (wf[i + 1] !== 0) {
            const entity = this.entities.get(wf[i]);
            if (entity) setWorldTransforms(entity, {}, false);
          }
        }
      }
    }

    if (payload.body_poses_flat) this.applyBodyPosesFlat(payload.body_poses_flat);
    else if (payload.body_poses.length > 0) this.applyBodyPoses(payload.body_poses);
    const t2 = now ? now() : 0;

    // Both hook passes use one snapshot. A component attached during a hook waits for the
    // next phase, regardless of the order of entities or components.
    if (this.hooksDirty) this.rebuildHookLists();
    const fixedSnapshot = this.fixedHooks;
    const updateSnapshot = this.updateHooks;
    const physicsSnapshot =
      payload.phase === 'physics' && payload.physics_events && payload.physics_events.length > 0
        ? new Map(Array.from(this.scriptedEntities, (entity) => [entity, [...entity.components]]))
        : null;

    if (this.unstartedHooks.length > 0) {
      const toStart = this.unstartedHooks;
      this.unstartedHooks = [];
      let i = 0;
      try {
        for (; i < toStart.length; i += 1) {
          const [entity, comp] = toStart[i];
          if (entity.isAlive && !this.startedComponents.has(comp)) {
            this.startedComponents.add(comp);
            comp.onStart?.();
          }
        }
      } finally {
        if (i + 1 < toStart.length) {
          this.unstartedHooks = toStart.slice(i + 1).concat(this.unstartedHooks);
        }
      }
    }
    const t3 = now ? now() : 0;

    // The callbacks of the interface run also while the game is paused, as a pause menu needs.
    if (payload.ui_events.length > 0) interfaceBridge.dispatch(payload.ui_events);

    if (payload.phase === 'physics') {
      if (physicsSnapshot)
        this.dispatchPhysicsEvents(payload.physics_events ?? [], physicsSnapshot);
    } else if (payload.phase === 'fixed_update') {
      this.inFixedUpdate = true;
      try {
        for (let i = 0; i < fixedSnapshot.length; i += 1) {
          const [entity, comp] = fixedSnapshot[i];
          if (entity.isAlive) comp.onFixedUpdate!(payload.fixed_dt);
        }
      } finally {
        this.inFixedUpdate = false;
      }
    } else {
      const { paused } = runtimeGame;
      for (let i = 0; i < updateSnapshot.length; i += 1) {
        const [entity, comp] = updateSnapshot[i];
        if (entity.isAlive && (!paused || (comp.constructor as typeof Component).runsWhenPaused)) {
          comp.onUpdate!(payload.dt);
        }
      }
    }

    // 3. Emit synchronized entity component state back to Rust ECS World
    const t4 = now ? now() : 0;
    const useNativeBatch = nativeMode && this.pendingSpawns.length === 0;
    if (this.pendingSpawns.length > 0) this.pendingCommands.unshift(...this.pendingSpawns);
    this.flushEntityStateUpdates(useNativeBatch);
    // All local changes must reach Rust before tree and world position commands.
    if (this.pendingTreeCommands.length > 0) this.pendingCommands.push(...this.pendingTreeCommands);
    if (this.pendingInterpolationResets.size > 0) {
      for (const id of this.pendingInterpolationResets) {
        if (this.canInterpolate(this.entities.get(id)))
          this.pendingCommands.push({ op: 'reset_interpolation', id });
      }
    }
    if (this.pendingImpulses.length > 0) {
      for (let i = 0; i < this.pendingImpulses.length; i += 1) {
        const imp = this.pendingImpulses[i];
        const entity = this.entities.get(imp.id);
        if (entity?.isAlive && entity[engineData].body?.kind === 'dynamic') {
          this.pendingCommands.push(imp);
        }
      }
    }
    const uiCmds = interfaceBridge.flush();
    if (uiCmds.length > 0) this.pendingCommands.push(...uiCmds);
    const t5 = now ? now() : 0;
    this.lastSyncUs = t2 - t1;
    this.lastActiveUs = t3 - t2;
    this.lastHooksUs = t4 - t3;
    this.lastFlushUs = t5 - t4;
    return false;
  }
}
