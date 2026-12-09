import type { Component, ComponentClass, ComponentConstructor } from './Component';
import type { ComponentProps } from './ComponentProps';
import type { Mesh3D } from './Mesh3D';
import type { PointLight } from './PointLight';
import type { SpotLight } from './SpotLight';
import type { Sprite2D } from './Sprite2D';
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
  sprite2d: Sprite2D | null;
  transform3d: Transform3D;
  mesh3d: Mesh3D | null;
  pointLight: PointLight | null;
  spotLight: SpotLight | null;
  readonly isAlive: boolean;
  readonly parent: Entity | null;
  readonly children: readonly Entity[];
  findChild(name: string): Entity | null;
  addComponent<T extends Component>(
    ComponentType: ComponentConstructor<T>,
    props?: ComponentProps<T>,
  ): T;
  getComponent<T extends Component>(ctor: ComponentClass<T>): T | null;
  /** Removes the entity. Each of its components gets `onDestroy()`. */
  destroy(): void;
}
