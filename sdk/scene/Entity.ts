import type { Component, ComponentClass, ComponentConstructor } from './Component';
import type { ComponentProps } from './ComponentProps';
import type { EngineData } from './EngineData';
import type { EngineDataClass } from './EngineDataClass';
import type { Transform2D } from './Transform2D';
import type { Transform3D } from './Transform3D';

/**
 * An entity of the scene. It can have transforms, a sprite or a mesh, a light, and the components of
 * the game. Make one with `this.scene.spawn()`.
 */
export interface Entity {
  readonly id: number;
  name: string;
  tag: string;
  transform2d: Transform2D;
  transform3d: Transform3D;
  readonly isAlive: boolean;
  /** Gives the engine data of this type, or null when the entity has none. */
  get<T extends EngineData>(type: EngineDataClass<T>): T | null;
  addComponent<T extends Component>(
    ComponentType: ComponentConstructor<T>,
    props?: ComponentProps<T>,
  ): T;
  getComponent<T extends Component>(ctor: ComponentClass<T>): T | null;
  /** Removes the entity. Each of its components gets `onDestroy()`. */
  destroy(): void;
}
