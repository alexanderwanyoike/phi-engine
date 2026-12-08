import type { Color } from '../math/Color';
import { queueEntityParent, queueEntityWorldPosition } from '../runtime/internal';
import type { Component, ComponentClass, ComponentSpec } from './Component';
import type { Entity } from './Entity';
import type { MeshShape3D } from './Mesh3D';
import type { Shape2D } from './Sprite2D';
import type { SpotLightOptions } from './SpotLight';
import type { Transform2D } from './Transform2D';
import type { Transform3D } from './Transform3D';

/** C has the component type of each spec, so each spec checks its props against its own type. */
export interface EntityBlueprint<C extends readonly Component[] = Component[]> {
  name?: string;
  tag?: string;
  parent?: Entity;
  children?: EntityBlueprint[];
  transform2d?: Partial<Transform2D>;
  sprite2d?: {
    color?: Color;
    emissive?: number;
    shape?: Shape2D;
    visible?: boolean;
  };
  transform3d?: Partial<Transform3D>;
  mesh3d?: {
    shape?: MeshShape3D;
    albedo?: Color;
    metallic?: number;
    roughness?: number;
    emissive?: Color;
    emissiveStrength?: number;
    visible?: boolean;
  };
  pointLight?: {
    color: Color;
    intensity: number;
    radius: number;
  };
  spotLight?: SpotLightOptions;
  components?: { [K in keyof C]: ComponentSpec<C[K]> };
}

export interface SceneAccessor {
  [queueEntityParent](entity: Entity, parent: Entity | null, keepWorld: boolean): void;
  [queueEntityWorldPosition](
    id: number,
    position: [number, number] | [number, number, number],
  ): void;
  spawn<const C extends readonly Component[]>(blueprint: EntityBlueprint<C>): Entity;
  destroy(entity: Entity): void;
  findByName(name: string): Entity | null;
  findByTag(tag: string): Entity[];
  findAllWith<T extends Component>(ctor: ComponentClass<T>): T[];
  entityCount(): number;
}
