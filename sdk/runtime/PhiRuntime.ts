import type {
  AnimationModelWire,
  AnimatorUpdateWire,
  AnimatorWire,
  PlayAnimationWire,
  SetAnimationLayerWire,
  StopAnimationWire,
} from './AnimationWire';
import { MeshSource } from './MeshSource';
import type { CharacterBodyOptions } from '../physics/CharacterBodyOptions';
import { Mesh3D } from '../scene/Mesh3D';
import { PointLight } from '../scene/PointLight';
import { SpotLight } from '../scene/SpotLight';
import { Sprite2D } from '../scene/Sprite2D';
import { applyTransform2DValues } from '../scene/Transform2D';
import { applyTransform3DValues, Transform3D } from '../scene/Transform3D';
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
import { EntityValues } from './EntityValues';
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
  componentAttached,
  componentName,
  markEntityChanged,
  markEntityDestroyed,
  engineData,
  physicsRotation,
  physicsVelocity,
  queueEntityParent,
  queueEntityWorldPosition,
  setEntityParent,
  syncAnimator,
  watchEntity,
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
    albedo: mesh.albedo.toArray(),
    metallic: mesh.metallic,
    roughness: mesh.roughness,
    emissive: mesh.emissive.toArray(),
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
    color: light.color.toArray(),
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
  animator?: AnimatorWire;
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
  collision_layers: readonly string[];
  sound_paths?: string[];
  /** The current data of the entities that the scripts have not accepted, in tree order. */
  new_entities: WireEntity[];
  image_sizes: ImageSizesWire;
  prefabs: Record<string, WirePrefabNode[]> | null;
  asset_states: AssetStateWire[];
  animation_models: Record<string, AnimationModelWire> | null;
  animator_updates: AnimatorUpdateWire[];
  world_transforms: WireTransformUpdate[];
  local_transforms: WireTransformUpdate[];
  stale_tree: boolean;
  removed_ids: number[];
  parent_updates: { id: number; parent: number | null; parent_index: number | null }[];
  body_poses: WireBodyPose3D[];
  physics_events?: WirePhysicsEvent[];
  interpolated_poses: WireInterpolatedPose3D[];
  rejected_spawns: number[];
  /** Entities that left the world without a script despawn and refused spawns, sorted by id. */
  dead_ids: number[];
  last_step_failed: boolean;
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
      color: pointLight.color.toArray(),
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

  /** Rust sends entities again if a step fails. This prevents the scripts from adding one twice. */
  private lastAddedWorldId = 0;

  private readonly sharedValues = new Map<number, EntityValues>();

  private lastSentIds: number[] = [];

  /** Entities whose transform changed. flush compares them with the values that Rust has. */
  private readonly changedEntities = new Set<RuntimeEntity>();

  /** Entities whose engine data a script got. flush compares them in each phase. */
  private readonly watchedEntities = new Set<RuntimeEntity>();

  /**
   * The position of each entity in `entities`, which is the order of the sync commands and of
   * the hook passes.
   */
  private readonly creationOrder = new WeakMap<RuntimeEntity, number>();

  private nextCreationOrder = 0;

  /**
   * The entities with components, in creation order. The hook passes visit only these. An entity
   * that left `entities` stays here until the next snapshot.
   */
  private scriptedEntities: RuntimeEntity[] = [];

  /** The ids that the world of Rust has. Rust sends only the changes, so the runtime keeps the set. */
  private readonly rustIds = new Set<number>();

  private pendingCommands: OutCommand[] = [];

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
      }
      const [root] = entities;
      if (options.name !== undefined) root.name = options.name;
      if (options.tag !== undefined) root.tag = options.tag;
      applyPrefabTransforms(root, transforms);
      if (transforms.transform2d) root.hasTransform2d = true;
      if (transforms.transform3d) root.hasTransform3d = true;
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

    this.addEntity(entity);
    entity[setEntityParent](parent);
    if (parent) setWorldTransforms(entity, {}, true);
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
    for (const e of this.entities.values()) {
      if (e.isAlive && e.name === name) return e;
    }
    return null;
  }

  findByTag(tag: string): Entity[] {
    const out: Entity[] = [];
    for (const e of this.entities.values()) {
      if (e.isAlive && e.tag === tag) out.push(e);
    }
    return out;
  }

  findAllWith<T extends Component>(ctor: ComponentClass<T>): T[] {
    const out: T[] = [];
    for (const e of this.entities.values()) {
      const comp = e.isAlive ? e.getComponent(ctor) : null;
      if (comp) out.push(comp);
    }
    return out;
  }

  entityCount(): number {
    return this.entities.size;
  }

  // --- EngineOutputBus ---

  playAnimation(args: PlayAnimationWire): void {
    this.pendingCommands.push({ op: 'play_animation', ...args });
  }

  setAnimationLayer(args: SetAnimationLayerWire): void {
    this.pendingCommands.push({ op: 'set_animation_layer', ...args });
  }

  stopAnimation(args: StopAnimationWire): void {
    this.pendingCommands.push({ op: 'stop_animation', ...args });
  }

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
      if (this.sharedValues.get(id)?.hasPositionChange(entity) !== false) {
        return entity.transform3d.position;
      }
      return this.interpolation.position(id, 1) ?? entity.transform3d.position;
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

  private applyBodyPoses(poses: WireBodyPose3D[]): void {
    for (const pose of poses) {
      const entity = this.entities.get(pose.id);
      if (entity) {
        const [x, y, z] = pose.position;
        if (!entity.hasTransform3d) entity.transform3d = new Transform3D();
        entity.hasTransform3d = true;
        entity.transform3d.x = x;
        entity.transform3d.y = y;
        entity.transform3d.z = z;
        entity.transform3d[physicsRotation](new Quaternion(...pose.rotation));
        entity[engineData].body?.[physicsVelocity](
          new Vector3(...pose.linear_velocity),
          new Vector3(...pose.angular_velocity),
        );
        this.sharedValues.get(pose.id)?.acceptPhysicsPose(entity);
      }
    }
  }

  private syncPhaseTransforms(payload: StepInputWire): void {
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
    for (const update of payload.world_transforms) {
      const entity = this.entities.get(update.id);
      if (entity) setWorldTransforms(entity, update, !update.use_local || entity.parent !== null);
    }
    for (const update of payload.local_transforms) {
      const entity = this.entities.get(update.id);
      // Replaying an acknowledgment could erase a local edit made before a script threw.
      if (entity && !this.appliedLocalTransforms.has(update.id)) {
        setLocalTransforms(entity, update);
        this.sharedValues
          .get(entity.id)
          ?.acceptTransforms(entity, Boolean(update.transform2d), Boolean(update.transform3d));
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
    if (we.animator) entity[syncAnimator](we.animator, this);
    // Store the values from Rust now, because component properties can change them.
    const values = new EntityValues();
    values.update(entity, this.collisionLayers);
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
    this.addEntity(entity);
    this.sharedValues.set(we.id, values);
    return entity;
  }

  /** Adds the entity in the creation order, and marks it so that flush compares it once. */
  private addEntity(entity: RuntimeEntity): void {
    const replaced = this.entities.get(entity.id);
    // A Map keeps the place of a key that it already has.
    const order = replaced ? this.creationOrder.get(replaced) : undefined;
    this.creationOrder.set(entity, order ?? this.nextCreationOrder);
    if (order === undefined) this.nextCreationOrder += 1;
    this.entities.set(entity.id, entity);
    this.changedEntities.add(entity);
    if (entity.components.length > 0) this.insertScripted(entity);
  }

  [markEntityChanged](entity: RuntimeEntity): void {
    this.changedEntities.add(entity);
  }

  [watchEntity](entity: RuntimeEntity): void {
    this.watchedEntities.add(entity);
  }

  [componentAttached](entity: RuntimeEntity): void {
    // An entity that is not in `entities` yet joins the list when the runtime adds it.
    if (entity.components.length === 1 && this.entities.get(entity.id) === entity) {
      this.insertScripted(entity);
    }
  }

  /** The component list of each entity with components, in creation order. */
  private hookSnapshot(): Map<RuntimeEntity, Component[]> {
    this.scriptedEntities = this.scriptedEntities.filter(
      (entity) => this.entities.get(entity.id) === entity,
    );
    return new Map(this.scriptedEntities.map((entity) => [entity, [...entity.components]]));
  }

  private insertScripted(entity: RuntimeEntity): void {
    const order = this.creationIndex(entity);
    let low = 0;
    let high = this.scriptedEntities.length;
    while (low < high) {
      const middle = Math.floor((low + high) / 2);
      if (this.creationIndex(this.scriptedEntities[middle]) <= order) low = middle + 1;
      else high = middle;
    }
    this.scriptedEntities.splice(low, 0, entity);
  }

  private creationIndex(entity: RuntimeEntity): number {
    const index = this.creationOrder.get(entity);
    if (index === undefined) throw new Error(`Entity ${entity.id} has no creation order.`);
    return index;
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
      this.sharedValues.delete(id);
      if (entity?.isAlive) {
        for (const message of entity[markEntityDestroyed]()) {
          this.pendingCommands.push({ op: 'lifecycle_error', message });
        }
      }
    }
  }

  /** Removes the entities that another tool removed from the world. */
  private removeMissingEntities(removedIds: number[], deadIds: number[]): void {
    const gone: RuntimeEntity[] = [];
    for (const id of [...removedIds, ...deadIds]) {
      const entity = this.entities.get(id);
      if (entity && (id > 0 || this.acceptedLocalIds.has(id)) && !this.rustIds.has(id))
        gone.push(entity);
    }
    // The destruction order of separate trees follows the order of this set.
    gone.sort((a, b) => this.creationIndex(a) - this.creationIndex(b));
    const missing = new Set(gone);
    if (!missing.size) return;
    const pendingIds = new Set(this.pendingSpawns.flatMap(spawnIds));
    const pending = [...missing];
    while (pending.length) {
      const entity = pending.pop();
      if (entity) {
        for (const child of entity.children) {
          if (!this.rustIds.has(child.id) && !pendingIds.has(child.id) && !missing.has(child)) {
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

  /** Applies the changes to the ids of the world of Rust since the last step. */
  private syncRustIds(payload: StepInputWire): void {
    if (!payload.last_step_failed) {
      for (const command of this.pendingSpawns) {
        for (const id of spawnIds(command)) this.rustIds.add(id);
      }
    }
    for (const id of payload.rejected_spawns) this.rustIds.delete(id);
    for (const { id } of payload.new_entities) this.rustIds.add(id);
    for (const id of payload.removed_ids) this.rustIds.delete(id);
    for (const id of payload.dead_ids) this.rustIds.delete(id);
  }

  private endScene(): void {
    try {
      this.destroyEntities(new Set(this.entities.values()));
    } finally {
      this.entities.clear();
      this.scriptedEntities = [];
      this.rustIds.clear();
      this.sharedValues.clear();
      this.changedEntities.clear();
      this.watchedEntities.clear();
      this.pendingSpawns = [];
      this.pendingTreeCommands = [];
      this.acceptedLocalIds.clear();
      this.prefabs.clear();
      this.deferredDestructions.clear();
      interfaceBridge.clear();
    }
  }

  /**
   * Sends each entity that a script changed. Only the changed and watched entities can differ
   * from the values that Rust has, so the other entities of the level cost nothing here.
   */
  private flushEntityStateUpdates(): void {
    for (const entity of this.watchedEntities) {
      if (!this.isCurrent(entity)) this.watchedEntities.delete(entity);
    }
    const candidates = [...new Set([...this.changedEntities, ...this.watchedEntities])]
      .filter((entity) => this.isCurrent(entity))
      .sort((a, b) => (this.creationOrder.get(a) ?? 0) - (this.creationOrder.get(b) ?? 0));
    for (const e of candidates) {
      if (this.hasChanged(e)) {
        this.lastSentIds.push(e.id);
        this.pendingCommands.push({
          op: 'sync_entity',
          id: e.id,
          ...serializeEntity(e, this.collisionLayers),
        });
      }
    }
    // After an error above, the next flush compares the same entities again.
    this.changedEntities.clear();
  }

  private isCurrent(entity: RuntimeEntity): boolean {
    return entity.isAlive && this.entities.get(entity.id) === entity;
  }

  /** Makes the scripts send the changes from the last step again. */
  private forgetLastSentValues(): void {
    for (const id of this.lastSentIds) {
      this.sharedValues.delete(id);
      const entity = this.entities.get(id);
      if (entity) this.changedEntities.add(entity);
    }
  }

  /** Finds out if an entity changed since the last call, and stores its current values. */
  private hasChanged(e: RuntimeEntity): boolean {
    let values = this.sharedValues.get(e.id);
    if (!values) {
      values = new EntityValues();
      this.sharedValues.set(e.id, values);
    }
    return values.update(e, this.collisionLayers);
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

  /** Called by phi_script in each active script phase. */
  step(payloadJson: string): string {
    this.pendingCommands = [];
    try {
      return this.runPhase(payloadJson);
    } catch (error) {
      const reports = this.pendingCommands.flatMap((command) =>
        command.op === 'lifecycle_error' && typeof command.message === 'string'
          ? [command.message]
          : [],
      );
      if (!reports.length) throw error;
      throw withCleanupErrors(error, reports);
    }
  }

  private applyAnimatorUpdates(updates: readonly AnimatorUpdateWire[]): void {
    for (const update of updates) {
      this.entities.get(update.id)?.[syncAnimator](update.animator, this);
    }
  }

  private runPhase(payloadJson: string): string {
    const payload = JSON.parse(payloadJson) as StepInputWire;

    syncImageSizes(payload.image_sizes);
    assetBridge.sync(payload.asset_states);
    assetBridge.syncAnimationModels(payload.animation_models);
    if (payload.sound_paths) runtimeAudio.syncPaths(payload.sound_paths);
    this.pendingImpulses = [];
    this.pendingInterpolationResets.clear();
    this.interpolation.sync(payload.interpolated_poses, payload.interpolation_enabled);
    this.collisionLayers = payload.collision_layers;
    this.syncRustIds(payload);
    for (const id of this.destroyedDuringPhase.keys()) {
      if (!this.rustIds.has(id)) this.destroyedDuringPhase.delete(id);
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
    if (payload.phase === 'end_scene') {
      // The last query snapshot can include new colliders. Give them identities, not scripts.
      this.addNewEntities(payload.new_entities, false);
      this.applyAnimatorUpdates(payload.animator_updates);
      this.endScene();
      this.destroyedDuringPhase.clear();
      return JSON.stringify(this.pendingCommands);
    }
    if (payload.prefabs) this.prefabs = new Map(Object.entries(payload.prefabs));
    this.staleTree = payload.stale_tree;
    this.applyAnimatorUpdates(payload.animator_updates);
    this.removeRejectedSpawns(payload.rejected_spawns);
    this.addNewEntities(payload.new_entities);
    this.syncPhaseTransforms(payload);
    if (payload.last_step_failed) this.restorePendingParents();
    try {
      this.removeMissingEntities(payload.removed_ids, payload.dead_ids);
    } finally {
      // A removed parent's onDestroy still reads the snapshot until the runtime unlinks the child.
      for (const update of payload.world_transforms) {
        if (update.use_local) {
          const entity = this.entities.get(update.id);
          if (entity) setWorldTransforms(entity, {}, false);
        }
      }
    }

    this.applyBodyPoses(payload.body_poses);

    // Both hook passes use one snapshot. A component attached during a hook waits for the
    // next phase, regardless of the order of entities or components.
    const active = this.hookSnapshot();
    for (const [entity, components] of active) {
      for (const comp of components) {
        if (!entity.isAlive) break;
        if (!this.startedComponents.has(comp)) {
          this.startedComponents.add(comp);
          comp.onStart?.();
        }
      }
    }

    // The callbacks of the interface run also while the game is paused, as a pause menu needs.
    interfaceBridge.dispatch(payload.ui_events);

    if (payload.phase === 'physics') {
      this.dispatchPhysicsEvents(payload.physics_events ?? [], active);
    } else {
      for (const [entity, components] of active) {
        for (const comp of components) {
          if (!entity.isAlive) break;
          if (payload.phase === 'fixed_update') {
            this.inFixedUpdate = true;
            try {
              comp.onFixedUpdate?.(payload.fixed_dt);
            } finally {
              this.inFixedUpdate = false;
            }
          } else if (!runtimeGame.paused || (comp.constructor as typeof Component).runsWhenPaused) {
            comp.onUpdate?.(payload.dt);
          }
        }
      }
    }

    // 3. Emit synchronized entity component state back to Rust ECS World
    this.pendingCommands.unshift(...this.pendingSpawns);
    this.flushEntityStateUpdates();
    // All local changes must reach Rust before tree and world position commands.
    this.pendingCommands.push(...this.pendingTreeCommands);
    for (const id of this.pendingInterpolationResets) {
      if (this.canInterpolate(this.entities.get(id)))
        this.pendingCommands.push({ op: 'reset_interpolation', id });
    }
    const impulses = this.pendingImpulses.filter(({ id }) => {
      const entity = this.entities.get(id);
      return entity?.isAlive && entity[engineData].body?.kind === 'dynamic';
    });
    this.pendingCommands.push(...impulses, ...interfaceBridge.flush());
    return JSON.stringify(this.pendingCommands);
  }
}
