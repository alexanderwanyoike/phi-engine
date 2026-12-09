import { MeshSource } from './MeshSource';
import { Mesh3D } from '../scene/Mesh3D';
import { PointLight } from '../scene/PointLight';
import { SpotLight } from '../scene/SpotLight';
import { Sprite2D } from '../scene/Sprite2D';
import { Transform2D } from '../scene/Transform2D';
import { Transform3D } from '../scene/Transform3D';
import type { Component, ComponentClass, ComponentConstructor } from '../scene/Component';
import { Entity } from '../scene/Entity';
import type { EntityBlueprint, SceneAccessor } from '../scene/SceneAccessor';
import type { ShadowMarkerPatch } from '../scene/ShadowMarkerPatch';
import { EntityValues } from './EntityValues';
import { Color } from '../math/Color';
import type { EngineOutputBus } from './EngineOutputBus';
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

interface WireEntity {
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
    rot_x: number;
    rot_y: number;
    rot_z: number;
    scale_x: number;
    scale_y: number;
    scale_z: number;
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
  /** The current data of the entities that the scripts have not accepted, in ID order. */
  new_entities: WireEntity[];
  /** All the entities in the world. */
  live_ids: number[];
  last_step_failed: boolean;
}

interface OutCommand {
  op: string;
  [key: string]: unknown;
}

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
      rot_x: e.transform3d.rotX,
      rot_y: e.transform3d.rotY,
      rot_z: e.transform3d.rotZ,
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

function serializeSpawn(e: Entity): OutCommand {
  return {
    op: 'spawn',
    local_id: e.id,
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

  private nextLocalId = -1;

  /** The components whose onStart() has run. It is weak, so removed components do not stay. */
  private readonly startedComponents = new WeakSet<Component>();

  constructor() {
    Audio.attach(this);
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

  spawn<const C extends readonly Component[]>(blueprint: EntityBlueprint<C>): Entity {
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
        entity.addComponent(spec.type, spec.props);
      }
    }

    this.entities.set(id, entity);
    this.pendingCommands.push(serializeSpawn(entity));
    return entity;
  }

  destroy(entity: Entity): void {
    if (!entity.isAlive) return;
    entity.markDestroyed();
    this.entities.delete(entity.id);
    this.sharedValues.delete(entity.id);
    this.pendingCommands.push({ op: 'despawn', id: entity.id });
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
    for (const entity of newEntities) {
      if (entity.id > this.lastAddedWorldId) {
        this.addWorldEntity(entity);
        this.lastAddedWorldId = entity.id;
      }
    }
  }

  private addWorldEntity(we: WireEntity): void {
    const entity = new Entity(we.id, we.name ?? '', we.tag ?? '', this, (m) => this.log(m));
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
      entity.sprite2d = new Sprite2D({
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
        rotX: we.transform3d.rot_x,
        rotY: we.transform3d.rot_y,
        rotZ: we.transform3d.rot_z,
        scaleX: we.transform3d.scale_x,
        scaleY: we.transform3d.scale_y,
        scaleZ: we.transform3d.scale_z,
      });
      entity.hasTransform3d = true;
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
  private endScene(): void {
    const errors: unknown[] = [];
    Array.from(this.entities.values()).forEach((entity) => {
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
      this.endScene();
      return JSON.stringify(this.pendingCommands);
    }
    this.addNewEntities(payload.new_entities);
    this.removeMissingEntities(new Set(payload.live_ids));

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
    this.pendingCommands.push(...interfaceBridge.flush());
    return JSON.stringify(this.pendingCommands);
  }
}
