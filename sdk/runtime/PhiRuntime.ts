import { MeshSource } from './MeshSource';
import { Mesh3D } from '../scene/Mesh3D';
import { PointLight } from '../scene/PointLight';
import { SpotLight } from '../scene/SpotLight';
import { Sprite2D } from '../scene/Sprite2D';
import { Transform2D } from '../scene/Transform2D';
import { Transform3D } from '../scene/Transform3D';
import type { Component, ComponentClass, ComponentConstructor } from '../scene/Component';
import { Entity } from '../scene/Entity';
import type { PrefabPath } from '../scene/PrefabPath';
import type { PrefabSpawnOptions } from '../scene/PrefabSpawnOptions';
import type {
  CheckedEntityBlueprint,
  EntityBlueprintInput,
  SceneAccessor,
} from '../scene/SceneAccessor';
import type { ShadowMarkerPatch } from '../scene/ShadowMarkerPatch';
import { EntityValues } from './EntityValues';
import { applyPrefabTransforms } from './applyPrefabTransforms';
import { validatePrefabTransforms } from './validatePrefabTransforms';
import { Color } from '../math/Color';
import type { EngineOutputBus } from './EngineOutputBus';
import { assetBridge } from './AssetBridge';
import type { AssetStateWire } from './AssetStateWire';
import type { SoundName } from '../audio/SoundName';
import type { InputSnapshotWire } from '../input/InputService';
import { Audio } from '../audio/Audio';
import { Camera } from '../render/Camera';
import { runtimeEnvironment } from '../render/Environment';
import type { SkyLightPatch } from '../render/SkyLightPatch';
import { Input } from '../input/Input';
import { PostProcess } from '../render/PostProcess';
import { Game } from '../game/Game';
import { Scene } from '../scene/Scene';
import type { PauseReason } from '../game/PauseReason';
import { Time } from '../game/Time';
import { interfaceBridge } from './interfaceBridge';
import { Settings } from '../ui/Settings';
import type { ViewportWire } from './ViewportWire';
import type { UiEventWire } from './UiEventWire';
import { queueEntityParent, queueEntityWorldPosition, setEntityParent } from './internal';
import { setLocalTransforms, setWorldTransforms } from './WireTransforms';
import type { WireTransforms, WireTransformUpdate } from './WireTransforms';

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

interface WireEntity extends WireTransforms {
  id: number;
  parent: number | null;
  world_transform2d?: WireTransforms['transform2d'];
  world_transform3d?: WireTransforms['transform3d'];
  name: string | null;
  tag: string | null;
  sprite2d?: {
    color: [number, number, number, number];
    emissive: number;
    shape: string;
    visible: boolean;
  };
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

interface StepInputWire {
  phase: 'fixed_update' | 'update' | 'end_scene';
  dt: number;
  fixed_dt: number;
  elapsed: number;
  frame: number;
  paused: boolean;
  pause_reason: PauseReason | null;
  input: InputSnapshotWire;
  viewport: ViewportWire;
  /** The element events of this frame, in the update phase only. */
  ui_events: UiEventWire[];
  can_quit: boolean;
  /** The current data of the entities that the scripts have not accepted, in tree order. */
  new_entities: WireEntity[];
  prefabs: Record<string, WirePrefabNode[]> | null;
  asset_states: AssetStateWire[];
  world_transforms: WireTransformUpdate[];
  local_transforms: WireTransformUpdate[];
  stale_tree: boolean;
  removed_ids: number[];
  parent_updates: { id: number; parent: number | null; parent_index: number | null }[];
  /** All the entities in the world. */
  live_ids: number[];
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

function serializeEntity(e: Entity): Record<string, unknown> {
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
  if (e.sprite2d) {
    data.sprite2d = {
      color: e.sprite2d.color.toArray(),
      emissive: e.sprite2d.emissive,
      shape: e.sprite2d.shape,
      visible: e.sprite2d.visible,
    };
  }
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
  if (e.mesh3d) {
    data.mesh3d = serializeMesh3D(e.mesh3d);
  }
  if (e.pointLight) {
    data.point_light = {
      color: e.pointLight.color.toArray(),
      intensity: e.pointLight.intensity,
      radius: e.pointLight.radius,
      shadows: e.pointLight.shadows,
      shadow_depth_bias: e.pointLight.shadowDepthBias,
      shadow_normal_bias: e.pointLight.shadowNormalBias,
    };
  }
  if (e.spotLight) {
    data.spot_light = serializeSpotLight(e.spotLight);
  }
  return data;
}

function serializeSpawn(e: Entity): SpawnCommand {
  return {
    op: 'spawn',
    local_id: e.id,
    parent: e.parent?.id ?? null,
    name: e.name || null,
    tag: e.tag || null,
    ...serializeEntity(e),
  };
}

export class PhiRuntime implements SceneAccessor, EngineOutputBus {
  private readonly registry = new Map<string, ComponentConstructor>();

  private readonly entities = new Map<number, Entity>();

  /** Rust sends entities again if a step fails. This prevents the scripts from adding one twice. */
  private lastAddedWorldId = 0;

  private readonly sharedValues = new Map<number, EntityValues>();

  private lastSentIds: number[] = [];

  private pendingCommands: OutCommand[] = [];

  private pendingSpawns: SpawnCommand[] = [];

  private prefabs = new Map<string, WirePrefabNode[]>();

  private pendingTreeCommands: TreeCommand[] = [];

  private readonly destroying = new Set<Entity>();

  private staleTree = false;

  private readonly deferredDestructions = new Set<Entity>();

  private readonly acceptedLocalIds = new Set<number>();

  private readonly appliedParentUpdates = new Set<number>();

  private readonly appliedLocalTransforms = new Set<number>();

  private nextLocalId = -1;

  /** The components whose onStart() has run. It is weak, so removed components do not stay. */
  private readonly startedComponents = new WeakSet<Component>();

  constructor() {
    Audio.attach(this);
    assetBridge.attach(this);
    Camera.attach(this);
    runtimeEnvironment.attach(this);
    Game.attach(this);
    PostProcess.attach(this);
    Scene.attach(this);
    Settings.attach(this);
  }

  register(components: Record<string, ComponentConstructor>): void {
    for (const [name, ctor] of Object.entries(components)) {
      this.registry.set(name, ctor);
    }
  }

  // --- SceneAccessor ---

  spawn<const B extends EntityBlueprintInput>(blueprint: B & CheckedEntityBlueprint<B>): Entity {
    return this.spawnOne(blueprint, blueprint.parent ?? null);
  }

  spawnPrefab(path: PrefabPath, options: PrefabSpawnOptions = {}): Entity {
    const nodes = this.prefabs.get(path);
    if (!nodes) {
      if (assetBridge.knowsPrefab(path)) {
        throw new Error(
          `spawnPrefab: the models of prefab ${String(path)} are not ready. Call Assets.preload(['${String(path)}']) first.`,
        );
      }
      const example = this.prefabs.keys().next().value ?? 'prefabs/room.pfb';
      throw new Error(
        `spawnPrefab: the project has no prefab file ${String(path)}. Use a project prefab path, such as '${example}'.`,
      );
    }
    const parent = options.parent ?? null;
    this.requireSpawnParent(parent, 'spawnPrefab');
    validatePrefabTransforms(options);
    const entities: Entity[] = [];
    try {
      for (const node of nodes) {
        const id = this.nextLocalId;
        this.nextLocalId -= 1;
        const nodeParent = node.parent_index === null ? parent : entities[node.parent_index];
        const entity = this.addWorldEntity({
          ...node,
          id,
          parent: nodeParent?.id ?? null,
          scripts: node.scripts?.map(({ component, props }) => ({
            component,
            props: JSON.parse(JSON.stringify(props)) as Record<string, unknown>,
          })),
        });
        entities.push(entity);
        entity[setEntityParent](nodeParent);
        if (nodeParent) setWorldTransforms(entity, {}, true);
        this.sharedValues.delete(id);
      }
      const [root] = entities;
      if (options.name !== undefined) root.name = options.name;
      if (options.tag !== undefined) root.tag = options.tag;
      applyPrefabTransforms(root, options);
      if (options.transform2d) root.hasTransform2d = true;
      if (options.transform3d) root.hasTransform3d = true;
      const data = serializeEntity(root);
      this.pendingSpawns.push({
        op: 'spawn_prefab',
        path,
        local_ids: entities.map((entity) => entity.id),
        parent: parent?.id ?? null,
        name: options.name,
        tag: options.tag,
        transform2d: options.transform2d && data.transform2d,
        transform3d: options.transform3d && data.transform3d,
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

  private requireSpawnParent(parent: Entity | null, call: string): void {
    if (
      parent &&
      (!parent.isAlive ||
        this.destroying.has(parent) ||
        this.deferredDestructions.has(parent) ||
        this.entities.get(parent.id) !== parent)
    ) {
      throw new Error(
        `${call}: the parent ${parent.id} does not exist or was despawned. Use a live parent, such as this.entity.`,
      );
    }
  }

  private spawnOne(blueprint: EntityBlueprintInput, parent: Entity | null): Entity {
    this.requireSpawnParent(parent, 'spawn');
    const id = this.nextLocalId;
    this.nextLocalId -= 1;
    const entity = new Entity(id, blueprint.name ?? '', blueprint.tag ?? '', this, (m) =>
      this.log(m),
    );

    if (blueprint.transform2d || blueprint.sprite2d) {
      entity.transform2d = new Transform2D(blueprint.transform2d);
      entity.hasTransform2d = true;
    }
    if (blueprint.sprite2d) {
      entity.sprite2d = new Sprite2D(blueprint.sprite2d);
    }
    if (blueprint.transform3d || blueprint.mesh3d || blueprint.pointLight || blueprint.spotLight) {
      entity.transform3d = new Transform3D(blueprint.transform3d);
      entity.hasTransform3d = true;
    }
    if (blueprint.mesh3d) {
      entity.mesh3d = new Mesh3D(blueprint.mesh3d);
    }
    if (blueprint.pointLight) {
      entity.pointLight = new PointLight(
        blueprint.pointLight.color,
        blueprint.pointLight.intensity,
        blueprint.pointLight.radius,
      );
      entity.pointLight.shadows = blueprint.pointLight.shadows ?? entity.pointLight.shadows;
      entity.pointLight.shadowDepthBias =
        blueprint.pointLight.shadowDepthBias ?? entity.pointLight.shadowDepthBias;
      entity.pointLight.shadowNormalBias =
        blueprint.pointLight.shadowNormalBias ?? entity.pointLight.shadowNormalBias;
    }

    if (blueprint.spotLight) {
      entity.spotLight = new SpotLight(blueprint.spotLight);
    }

    if (blueprint.components) {
      for (const spec of blueprint.components) {
        const component = entity.addComponent(spec.type);
        if (spec.props) Object.assign(component, spec.props);
      }
    }

    this.entities.set(id, entity);
    entity[setEntityParent](parent);
    if (parent) setWorldTransforms(entity, {}, true);
    this.pendingSpawns.push(serializeSpawn(entity));
    for (const child of blueprint.children ?? []) {
      this.spawnOne(child, entity);
    }
    return entity;
  }

  destroy(entity: Entity): void {
    if (!entity.isAlive || this.destroying.has(entity) || this.deferredDestructions.has(entity))
      return;
    this.pendingTreeCommands.push({ op: 'despawn', id: entity.id });
    if (this.staleTree || this.pendingTreeCommands.some((command) => command.op === 'set_parent')) {
      this.deferredDestructions.add(entity);
      return;
    }
    const tree = new Set<Entity>();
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

  [queueEntityParent](entity: Entity, parent: Entity | null, keepWorld: boolean): void {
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

  preloadAssets(paths: readonly string[]): void {
    this.pendingCommands.push({ op: 'preload', paths: [...paths] });
  }

  playSound(sound: SoundName): void {
    this.pendingCommands.push({ op: 'play_sound', sound });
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

  setPostProcess(patch: { bloomIntensity?: number; saturation?: number; exposure?: number }): void {
    this.pendingCommands.push({
      op: 'set_post_process',
      bloom_intensity: patch.bloomIntensity ?? null,
      saturation: patch.saturation ?? null,
      exposure: patch.exposure ?? null,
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

  setTextScale(scale: number): void {
    this.pendingCommands.push({ op: 'set_text_scale', scale });
  }

  quit(): void {
    this.pendingCommands.push({ op: 'quit' });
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

  private addNewEntities(newEntities: WireEntity[]): void {
    // Creation advances an ID counter. Tree order can change before a retry.
    const byId = [...newEntities].sort((a, b) => a.id - b.id);
    for (const entity of byId) {
      if (entity.id > this.lastAddedWorldId) {
        this.addWorldEntity(entity);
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

  private addWorldEntity(we: WireEntity): Entity {
    const entity = new Entity(we.id, we.name ?? '', we.tag ?? '', this, (m) => this.log(m));
    setLocalTransforms(entity, we);
    entity.hasTransform2d = Boolean(we.transform2d);
    entity.hasTransform3d = Boolean(we.transform3d);
    if (we.sprite2d) {
      const c = we.sprite2d.color;
      entity.sprite2d = new Sprite2D({
        color: new Color(c[0], c[1], c[2], c[3]),
        emissive: we.sprite2d.emissive,
        shape: we.sprite2d.shape as Sprite2D['shape'],
        visible: we.sprite2d.visible,
      });
    }
    if (we.mesh3d) {
      entity.mesh3d = deserializeMesh3D(we.mesh3d);
    }
    if (we.point_light) {
      const pc = we.point_light.color;
      entity.pointLight = new PointLight(
        new Color(pc[0], pc[1], pc[2], pc[3]),
        we.point_light.intensity,
        we.point_light.radius,
      );
      entity.pointLight.shadows = we.point_light.shadows;
      entity.pointLight.shadowDepthBias = we.point_light.shadow_depth_bias;
      entity.pointLight.shadowNormalBias = we.point_light.shadow_normal_bias;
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
      entity.spotLight = new SpotLight({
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
    // Store the values from Rust now, because component properties can change them.
    const values = new EntityValues();
    values.update(entity);
    if (we.scripts) {
      for (const s of we.scripts) {
        const ctor = this.registry.get(s.component);
        if (ctor) {
          entity.addComponent(ctor, s.props);
        } else {
          this.log(`Warning: component '${s.component}' is not registered`);
        }
      }
    }
    this.entities.set(we.id, entity);
    this.sharedValues.set(we.id, values);
    return entity;
  }

  private destroyEntities(entities: Set<Entity>, removedIds: number[] = []): void {
    const pending = [...entities].filter(
      (entity) => !entity.parent || !entities.has(entity.parent),
    );
    const order: Entity[] = [];
    while (pending.length) {
      const entity = pending.pop();
      if (entity) {
        order.push(entity);
        pending.push(...entity.children.filter((child) => entities.has(child)));
      }
    }
    const confirmed = removedIds
      .map((id) => this.entities.get(id))
      .filter((entity): entity is Entity => entity !== undefined && entities.has(entity));
    const confirmedSet = new Set(confirmed);
    const destructionOrder = [
      ...confirmed,
      ...order.reverse().filter((entity) => !confirmedSet.has(entity)),
    ];
    for (const entity of destructionOrder) this.destroying.add(entity);
    const errors: unknown[] = [];
    for (const entity of destructionOrder) {
      try {
        if (entity.isAlive) entity.markDestroyed();
      } catch (error) {
        errors.push(error);
      } finally {
        this.entities.delete(entity.id);
        this.sharedValues.delete(entity.id);
        this.acceptedLocalIds.delete(entity.id);
        this.deferredDestructions.delete(entity);
        this.destroying.delete(entity);
      }
    }
    if (errors.length > 0) throw errors[0];
  }

  /** Removes the entities that another tool removed from the world. */
  private removeMissingEntities(liveIds: Set<number>, removedIds: number[]): void {
    const missing = new Set<Entity>();
    for (const entity of this.entities.values()) {
      if ((entity.id > 0 || this.acceptedLocalIds.has(entity.id)) && !liveIds.has(entity.id))
        missing.add(entity);
    }
    if (!missing.size) return;
    const pendingIds = new Set(this.pendingSpawns.flatMap(spawnIds));
    const pending = [...missing];
    while (pending.length) {
      const entity = pending.pop();
      if (entity) {
        for (const child of entity.children) {
          if (!liveIds.has(child.id) && !pendingIds.has(child.id) && !missing.has(child)) {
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
      this.sharedValues.clear();
      this.pendingSpawns = [];
      this.pendingTreeCommands = [];
      this.acceptedLocalIds.clear();
      this.prefabs.clear();
      this.deferredDestructions.clear();
      interfaceBridge.clear();
    }
  }

  /** Sends each entity that a script changed. */
  private flushEntityStateUpdates(): void {
    for (const e of this.entities.values()) {
      if (e.isAlive && this.hasChanged(e)) {
        this.lastSentIds.push(e.id);
        this.pendingCommands.push({ op: 'sync_entity', id: e.id, ...serializeEntity(e) });
      }
    }
  }

  /** Makes the scripts send the changes from the last step again. */
  private forgetLastSentValues(): void {
    this.lastSentIds.forEach((id) => this.sharedValues.delete(id));
  }

  /** Finds out if an entity changed since the last call, and stores its current values. */
  private hasChanged(e: Entity): boolean {
    let values = this.sharedValues.get(e.id);
    if (!values) {
      values = new EntityValues();
      this.sharedValues.set(e.id, values);
    }
    return values.update(e);
  }

  /** Called by `phi_script` on `Stage::FixedUpdate` and `Stage::Update`. */
  step(payloadJson: string): string {
    const payload = JSON.parse(payloadJson) as StepInputWire;
    this.pendingCommands = [];

    assetBridge.sync(payload.asset_states);
    Time.sync(payload.elapsed, payload.dt, payload.fixed_dt, payload.frame);
    Game.sync(payload.pause_reason, payload.can_quit);
    Input.sync(payload.input);
    interfaceBridge.sync(payload.viewport);
    Settings.sync(payload.viewport.text_scale);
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
      this.endScene();
      return JSON.stringify(this.pendingCommands);
    }
    if (payload.prefabs) this.prefabs = new Map(Object.entries(payload.prefabs));
    this.staleTree = payload.stale_tree;
    this.addNewEntities(payload.new_entities);
    this.syncPhaseTransforms(payload);
    if (payload.last_step_failed) this.restorePendingParents();
    try {
      this.removeMissingEntities(new Set(payload.live_ids), payload.removed_ids);
    } finally {
      // A removed parent's onDestroy still reads the snapshot until the runtime unlinks the child.
      for (const update of payload.world_transforms) {
        if (update.use_local) {
          const entity = this.entities.get(update.id);
          if (entity) setWorldTransforms(entity, {}, false);
        }
      }
    }

    // 1. Run onStart() for all newly attached components
    for (const ent of Array.from(this.entities.values())) {
      if (ent.isAlive) {
        for (const comp of ent.components) {
          if (!this.startedComponents.has(comp)) {
            this.startedComponents.add(comp);
            comp.onStart?.();
          }
        }
      }
    }

    // The callbacks of the interface run also while the game is paused, as a pause menu needs.
    interfaceBridge.dispatch(payload.ui_events);

    // 2. Execute phase lifecycle hook on all active components
    for (const ent of Array.from(this.entities.values())) {
      for (const comp of ent.components) {
        if (!ent.isAlive) break;
        if (payload.phase === 'fixed_update') {
          comp.onFixedUpdate?.(payload.fixed_dt);
        } else if (!Game.paused || (comp.constructor as typeof Component).runsWhenPaused) {
          comp.onUpdate?.(payload.dt);
        }
      }
    }

    // 3. Emit synchronized entity component state back to Rust ECS World
    this.pendingCommands.unshift(...this.pendingSpawns);
    this.flushEntityStateUpdates();
    // All local changes must reach Rust before tree and world position commands.
    this.pendingCommands.push(...this.pendingTreeCommands);
    this.pendingCommands.push(...interfaceBridge.flush());
    return JSON.stringify(this.pendingCommands);
  }
}
