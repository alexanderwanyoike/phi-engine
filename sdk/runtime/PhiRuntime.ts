import { Mesh3D } from '../scene/Mesh3D';
import { PointLight } from '../scene/PointLight';
import { SpotLight } from '../scene/SpotLight';
import { Sprite2D } from '../scene/Sprite2D';
import { Transform2D } from '../scene/Transform2D';
import { Transform3D } from '../scene/Transform3D';
import type { Component, ComponentClass, ComponentConstructor } from '../scene/Component';
import type { Entity } from '../scene/Entity';
import type { EntityBlueprint } from '../scene/SceneAccessor';
import { EntityValues } from './EntityValues';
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
import type { EngineOutputBus } from './EngineOutputBus';
import type { SoundName } from '../audio/SoundName';
import type { InputSnapshotWire } from '../input/InputService';
import { Audio } from '../audio/Audio';
import { Camera } from '../render/Camera';
import { runtimePhysics } from '../physics/Physics';
import type { RayHit } from '../physics/RayHit';
import type { RayOptions } from '../physics/RayOptions';
import { castShape, intersectRay, intersectShape } from './intersectRay';
import type { ColliderShape3D } from '../physics/ColliderShape3D';
import type { ShapeHit } from '../physics/ShapeHit';
import { Body } from '../physics/Body';
import { Input } from '../input/Input';
import { PostProcess } from '../render/PostProcess';
import { Game } from '../game/Game';
import { Scene } from '../scene/Scene';
import type { PauseReason } from '../game/PauseReason';
import { Time } from '../game/Time';
import { interfaceBridge } from './interfaceBridge';
import { engineData, physicsRotation, physicsVelocity } from './internal';
import { Settings } from '../ui/Settings';
import type { ViewportWire } from './ViewportWire';
import type { UiEventWire } from './UiEventWire';
import { validateCollisionLayers } from './validateCollisionLayers';
import { validateRayOptions } from './validateRayOptions';

interface WireEntity extends WirePhysicsData {
  id: number;
  name: string | null;
  tag: string | null;
  transform2d?: {
    x: number;
    y: number;
    rotation: number;
    scale_x: number;
    scale_y: number;
    z: number;
  };
  sprite2d?: {
    color: [number, number, number, number];
    emissive: number;
    shape: string;
    visible: boolean;
  };
  transform3d?: {
    x: number;
    y: number;
    z: number;
    /** `[x, y, z, w]` of a quaternion. */
    rotation: [number, number, number, number];
    scale_x: number;
    scale_y: number;
    scale_z: number;
  };
  mesh3d?: {
    shape: string;
    albedo: [number, number, number, number];
    metallic: number;
    roughness: number;
    emissive: [number, number, number, number];
    emissive_strength: number;
    visible: boolean;
  };
  point_light?: { color: [number, number, number, number]; intensity: number; radius: number };
  spot_light?: {
    color: [number, number, number, number];
    intensity: number;
    range: number;
    inner_angle: number;
    outer_angle: number;
    shadows: boolean;
  };
  scripts?: { component: string; props: Record<string, unknown> }[];
}

interface WireBodyPose3D {
  id: number;
  position: [number, number, number];
  rotation: [number, number, number, number];
  linear_velocity: [number, number, number];
  angular_velocity: [number, number, number];
}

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
  collision_layers: readonly string[];
  /** The current data of the entities that the scripts have not accepted, in ID order. */
  new_entities: WireEntity[];
  body_poses: WireBodyPose3D[];
  rejected_spawns: number[];
  /** All the entities in the world. */
  live_ids: number[];
  last_step_failed: boolean;
}

interface OutCommand {
  op: string;
  [key: string]: unknown;
}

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
  if (sprite2d) {
    data.sprite2d = {
      color: sprite2d.color.toArray(),
      emissive: sprite2d.emissive,
      shape: sprite2d.shape,
      visible: sprite2d.visible,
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
  if (mesh3d) {
    data.mesh3d = {
      shape: mesh3d.shape,
      albedo: mesh3d.albedo.toArray(),
      metallic: mesh3d.metallic,
      roughness: mesh3d.roughness,
      emissive: mesh3d.emissive.toArray(),
      emissive_strength: mesh3d.emissiveStrength,
      visible: mesh3d.visible,
    };
  }
  if (pointLight) {
    data.point_light = {
      color: pointLight.color.toArray(),
      intensity: pointLight.intensity,
      radius: pointLight.radius,
    };
  }
  if (spotLight) {
    data.spot_light = {
      color: spotLight.color.toArray(),
      intensity: spotLight.intensity,
      range: spotLight.range,
      inner_angle: spotLight.innerAngle,
      outer_angle: spotLight.outerAngle,
      shadows: spotLight.shadows,
    };
  }
  return { ...data, ...serializePhysicsData(e, layers) };
}

function serializeSpawn(e: RuntimeEntity, layers: readonly string[]): OutCommand {
  return {
    op: 'spawn',
    local_id: e.id,
    name: e.name || null,
    tag: e.tag || null,
    ...serializeEntity(e, layers),
  };
}

export class PhiRuntime implements EntityWorld, EngineOutputBus {
  private readonly registry = new Map<string, ComponentConstructor>();

  private readonly entities = new Map<number, RuntimeEntity>();

  private readonly destroyedDuringPhase = new Map<number, RuntimeEntity>();

  /** Rust sends entities again if a step fails. This prevents the scripts from adding one twice. */
  private lastAddedWorldId = 0;

  private readonly sharedValues = new Map<number, EntityValues>();

  private lastSentIds: number[] = [];

  private pendingCommands: OutCommand[] = [];

  private pendingImpulses: {
    op: 'apply_impulse';
    id: number;
    impulse: [number, number, number];
  }[] = [];

  private collisionLayers: readonly string[] = ['default'];

  private nextLocalId = -1;

  /** The components whose onStart() has run. It is weak, so removed components do not stay. */
  private readonly startedComponents = new WeakSet<Component>();

  constructor() {
    Audio.attach(this);
    Camera.attach(this);
    runtimePhysics.attach(this);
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

  spawn<const C extends readonly Component[]>(blueprint: EntityBlueprint<C>): Entity {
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

    if (blueprint.transform2d || blueprint.sprite2d || blueprint.collider2d) {
      entity.transform2d = new Transform2D(blueprint.transform2d);
      entity.hasTransform2d = true;
    }
    if (blueprint.sprite2d) {
      entity[engineData].sprite2d = new Sprite2D(blueprint.sprite2d);
    }
    if (
      blueprint.transform3d ||
      blueprint.mesh3d ||
      blueprint.pointLight ||
      blueprint.spotLight ||
      blueprint.collider3d
    ) {
      entity.transform3d = new Transform3D(blueprint.transform3d);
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
    }

    if (blueprint.spotLight) {
      entity[engineData].spotLight = new SpotLight(blueprint.spotLight);
    }

    spawnPhysicsData(entity, blueprint);

    if (blueprint.components) {
      for (const spec of blueprint.components) {
        entity.addComponent(spec.type, spec.props);
      }
    }

    const command = serializeSpawn(entity, this.collisionLayers);
    this.entities.set(id, entity);
    this.pendingCommands.push(command);
    return entity;
  }

  destroy(entity: RuntimeEntity): void {
    if (!entity.isAlive) return;
    try {
      entity.markDestroyed();
    } finally {
      this.destroyedDuringPhase.set(entity.id, entity);
      this.entities.delete(entity.id);
      this.sharedValues.delete(entity.id);
      this.pendingCommands.push({ op: 'despawn', id: entity.id });
    }
  }

  intersectRay(
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions,
  ): RayHit | null {
    validateRayOptions(options, this.collisionLayers);
    return intersectRay(
      from,
      direction,
      maxDistance,
      options,
      (id) => this.entities.get(id) ?? this.destroyedDuringPhase.get(id),
    );
  }

  castShape(
    shape: ColliderShape3D,
    from: Vector3,
    direction: Vector3,
    maxDistance: number,
    options: RayOptions,
  ): ShapeHit | null {
    validateRayOptions(options, this.collisionLayers, 'Physics.castShape');
    return castShape(
      shape,
      from,
      direction,
      maxDistance,
      options,
      (id) => this.entities.get(id) ?? this.destroyedDuringPhase.get(id),
    );
  }

  intersectShape(shape: ColliderShape3D, position: Vector3, options: RayOptions): Entity[] {
    validateRayOptions(options, this.collisionLayers, 'Physics.intersectShape');
    return intersectShape(
      shape,
      position,
      options,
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

  setPaused(paused: boolean): void {
    this.pendingCommands.push({ op: 'set_paused', paused });
  }

  setTextScale(scale: number): void {
    this.pendingCommands.push({ op: 'set_text_scale', scale });
  }

  quit(): void {
    this.pendingCommands.push({ op: 'quit' });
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

  log(message: string): void {
    this.pendingCommands.push({ op: 'log', message: String(message) });
  }

  // --- Host Bridge Execution ---

  private addNewEntities(newEntities: WireEntity[], attachScripts = true): void {
    for (const entity of newEntities) {
      if (entity.id > this.lastAddedWorldId) {
        this.addWorldEntity(entity, attachScripts);
        this.lastAddedWorldId = entity.id;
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

  private addWorldEntity(we: WireEntity, attachScripts: boolean): void {
    const entity = new RuntimeEntity(we.id, we.name ?? '', we.tag ?? '', this);
    if (we.transform2d) {
      entity.transform2d = new Transform2D({
        x: we.transform2d.x,
        y: we.transform2d.y,
        rotation: we.transform2d.rotation,
        scaleX: we.transform2d.scale_x,
        scaleY: we.transform2d.scale_y,
        z: we.transform2d.z,
      });
      entity.hasTransform2d = true;
    }
    if (we.sprite2d) {
      const c = we.sprite2d.color;
      entity[engineData].sprite2d = new Sprite2D({
        color: new Color(c[0], c[1], c[2], c[3]),
        emissive: we.sprite2d.emissive,
        shape: we.sprite2d.shape as Sprite2D['shape'],
        visible: we.sprite2d.visible,
      });
    }
    if (we.transform3d) {
      entity.transform3d = new Transform3D({
        x: we.transform3d.x,
        y: we.transform3d.y,
        z: we.transform3d.z,
        scaleX: we.transform3d.scale_x,
        scaleY: we.transform3d.scale_y,
        scaleZ: we.transform3d.scale_z,
      });
      entity.transform3d[physicsRotation](new Quaternion(...we.transform3d.rotation));
      entity.hasTransform3d = true;
    }
    if (we.mesh3d) {
      const a = we.mesh3d.albedo;
      const em = we.mesh3d.emissive;
      entity[engineData].mesh3d = new Mesh3D({
        shape: we.mesh3d.shape as Mesh3D['shape'],
        albedo: new Color(a[0], a[1], a[2], a[3]),
        metallic: we.mesh3d.metallic,
        roughness: we.mesh3d.roughness,
        emissive: new Color(em[0], em[1], em[2], em[3]),
        emissiveStrength: we.mesh3d.emissive_strength,
        visible: we.mesh3d.visible,
      });
    }
    if (we.point_light) {
      const pc = we.point_light.color;
      entity[engineData].pointLight = new PointLight(
        new Color(pc[0], pc[1], pc[2], pc[3]),
        we.point_light.intensity,
        we.point_light.radius,
      );
    }
    if (we.spot_light) {
      const {
        color,
        intensity,
        range,
        inner_angle: innerAngle,
        outer_angle: outerAngle,
        shadows,
      } = we.spot_light;
      entity[engineData].spotLight = new SpotLight({
        color: new Color(color[0], color[1], color[2], color[3]),
        intensity,
        range,
        // Rust's f32 pi/2 rounds above the JavaScript limit.
        innerAngle: Math.min(innerAngle, Math.PI / 2),
        outerAngle: Math.min(outerAngle, Math.PI / 2),
        shadows,
      });
    }
    hydratePhysicsData(entity, we);
    // Store the values from Rust now, because component properties can change them.
    const values = new EntityValues();
    values.update(entity);
    if (attachScripts && we.scripts) {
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
  }

  private removeRejectedSpawns(ids: number[]): void {
    for (const id of ids) {
      const entity = this.entities.get(id);
      this.entities.delete(id);
      this.sharedValues.delete(id);
      if (entity?.isAlive) entity.markDestroyed();
    }
  }

  /** Removes the entities that another tool removed from the world. */
  private removeMissingEntities(liveIds: Set<number>): void {
    for (const [id, ent] of Array.from(this.entities.entries())) {
      if (id > 0 && !liveIds.has(id)) {
        ent.markDestroyed();
        this.entities.delete(id);
        this.sharedValues.delete(id);
      }
    }
  }

  /**
   * Gives onDestroy() to each entity of the scene. An error in one entity does not stop the
   * other entities, and the step then gives the first error. An entity that an onDestroy()
   * spawns now never starts. Rust removes all entities and elements after this step.
   */
  private endScene(entities: readonly RuntimeEntity[]): void {
    const errors: unknown[] = [];
    entities.forEach((entity) => {
      // An earlier onDestroy() can destroy an entity of this list.
      if (!entity.isAlive) return;
      try {
        entity.markDestroyed();
      } catch (error) {
        errors.push(error);
      }
    });
    this.entities.clear();
    this.sharedValues.clear();
    interfaceBridge.clear();
    if (errors.length > 0) throw errors[0];
  }

  /** Sends each entity that a script changed. */
  private flushEntityStateUpdates(): void {
    for (const e of this.entities.values()) {
      if (e.isAlive && this.hasChanged(e)) {
        this.lastSentIds.push(e.id);
        this.pendingCommands.push({
          op: 'sync_entity',
          id: e.id,
          ...serializeEntity(e, this.collisionLayers),
        });
      }
    }
  }

  /** Makes the scripts send the changes from the last step again. */
  private forgetLastSentValues(): void {
    this.lastSentIds.forEach((id) => this.sharedValues.delete(id));
  }

  /** Finds out if an entity changed since the last call, and stores its current values. */
  private hasChanged(e: RuntimeEntity): boolean {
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
    this.pendingImpulses = [];
    const liveIds = new Set(payload.live_ids);
    for (const id of this.destroyedDuringPhase.keys()) {
      if (liveIds.has(id)) {
        this.pendingCommands.push({ op: 'despawn', id });
      } else {
        this.destroyedDuringPhase.delete(id);
      }
    }
    this.collisionLayers = payload.collision_layers;
    Time.sync(payload.elapsed, payload.dt, payload.fixed_dt, payload.frame);
    Game.sync(payload.pause_reason, payload.can_quit);
    Input.sync(payload.input);
    interfaceBridge.sync(payload.viewport);
    Settings.sync(payload.viewport.text_scale);
    interfaceBridge.begin(payload.last_step_failed);
    if (payload.last_step_failed) this.forgetLastSentValues();
    // A script error can end this step before the flush, so clear the list here.
    this.lastSentIds = [];
    if (payload.phase === 'end_scene') {
      // The last query snapshot can include new colliders. Give them identities, not scripts.
      this.addNewEntities(payload.new_entities, false);
      this.endScene(Array.from(this.entities.values()));
      this.destroyedDuringPhase.clear();
      return JSON.stringify(this.pendingCommands);
    }
    this.removeRejectedSpawns(payload.rejected_spawns);
    this.addNewEntities(payload.new_entities);
    this.removeMissingEntities(liveIds);
    this.applyBodyPoses(payload.body_poses);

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
    this.flushEntityStateUpdates();
    const impulses = this.pendingImpulses.filter(({ id }) => {
      const entity = this.entities.get(id);
      return entity?.isAlive && entity.get(Body)?.kind === 'dynamic';
    });
    this.pendingCommands.push(...impulses, ...interfaceBridge.flush());
    return JSON.stringify(this.pendingCommands);
  }
}
