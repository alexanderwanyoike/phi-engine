import type { Body } from '../physics/Body';
import type { Collider2D } from '../physics/Collider2D';
import type { Collider3D } from '../physics/Collider3D';
import type { CharacterBody2D } from '../physics/CharacterBody2D';
import type { CharacterBody3D } from '../physics/CharacterBody3D';
import type { Component, ComponentClass, ComponentConstructor } from '../scene/Component';
import type { ComponentProps } from '../scene/ComponentProps';
import type { EngineData } from '../scene/EngineData';
import type { EngineDataClass } from '../scene/EngineDataClass';
import type { Entity } from '../scene/Entity';
import type { Mesh3D } from '../scene/Mesh3D';
import type { PointLight } from '../scene/PointLight';
import type { SpotLight } from '../scene/SpotLight';
import type { Sprite2D } from '../scene/Sprite2D';
import { Transform2D } from '../scene/Transform2D';
import { Transform3D } from '../scene/Transform3D';
import type { EntityWorld } from './EntityWorld';
import * as internal from './internal';

/** An entity with the engine members that the runtime uses and game code does not see. */
export class RuntimeEntity implements Entity {
  public readonly id: number;

  public name: string;

  public tag: string;

  public transform2d: Transform2D;

  public hasTransform2d: boolean;

  public transform3d: Transform3D;

  public hasTransform3d: boolean;

  public readonly [internal.engineData]: {
    sprite2d: Sprite2D | null;
    mesh3d: Mesh3D | null;
    pointLight: PointLight | null;
    spotLight: SpotLight | null;
    body: Body | null;
    collider2d: Collider2D | null;
    collider3d: Collider3D | null;
    characterBody: CharacterBody2D | CharacterBody3D | null;
  } = {
    sprite2d: null,
    mesh3d: null,
    pointLight: null,
    spotLight: null,
    body: null,
    collider2d: null,
    collider3d: null,
    characterBody: null,
  };

  public readonly components: Component[] = [];

  private alive = true;

  private readonly world: EntityWorld;

  constructor(id: number, name: string, tag: string, world: EntityWorld) {
    this.id = id;
    this.name = name;
    this.tag = tag;
    this.transform2d = new Transform2D();
    this.hasTransform2d = false;
    this.transform3d = new Transform3D();
    this.hasTransform3d = false;
    this.world = world;
  }

  get isAlive(): boolean {
    return this.alive;
  }

  get<T extends EngineData>(type: EngineDataClass<T>): T | null {
    const { sprite2d, mesh3d, pointLight, spotLight, body, collider2d, collider3d, characterBody } =
      this[internal.engineData];
    if (sprite2d instanceof type) return sprite2d;
    if (mesh3d instanceof type) return mesh3d;
    if (pointLight instanceof type) return pointLight;
    if (spotLight instanceof type) return spotLight;
    if (body instanceof type) return body;
    if (collider2d instanceof type) return collider2d;
    if (collider3d instanceof type) return collider3d;
    if (characterBody instanceof type) return characterBody;
    return null;
  }

  addComponent<T extends Component>(
    ComponentType: ComponentConstructor<T>,
    props?: ComponentProps<T>,
  ): T {
    const instance = new ComponentType();
    instance[internal.entity] = this;
    instance[internal.scene] = this.world;
    if (props) {
      Object.assign(instance, props);
    }
    this.components.push(instance);
    return instance;
  }

  getComponent<T extends Component>(ctor: ComponentClass<T>): T | null {
    for (const c of this.components) {
      if (c instanceof ctor) {
        return c;
      }
    }
    return null;
  }

  destroy(): void {
    if (this.alive) {
      this.world.destroy(this);
    }
  }

  /**
   * Marks the entity as removed, runs the onDestroy() hook of each component and removes its
   * interface elements. An error in one component does not stop the other components, and
   * the first error is thrown after all of them.
   */
  markDestroyed(): void {
    this.alive = false;
    const errors: unknown[] = [];
    for (const comp of this.components) {
      try {
        comp.onDestroy?.();
      } catch (error) {
        errors.push(error);
      }
      comp[internal.removeUi]();
    }
    if (errors.length > 0) throw errors[0];
  }
}
