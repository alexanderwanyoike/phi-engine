import type { ColliderLayerOptions } from '../physics/ColliderLayerOptions';
import type { BodyOptions } from '../physics/Body';
import type { Collider2DOptions } from '../physics/Collider2D';
import type { Collider3DOptions } from '../physics/Collider3D';
import type { CharacterBodyOptions } from '../physics/CharacterBodyOptions';
import type { Color } from '../math/Color';
import { queueEntityWorldPosition } from '../runtime/internal';
import type { Component, ComponentClass, ComponentConstructor, ComponentSpec } from './Component';
import type { Entity } from './Entity';
import type { ComponentProps } from './ComponentProps';
import type { MeshShape3D } from './Mesh3D';
import type { PrefabPath } from './PrefabPath';
import type { PrefabSpawnOptions } from './PrefabSpawnOptions';
import type { Shape2D } from './Sprite2D';
import type { SpotLightOptions } from './SpotLight';
import type { Transform2D } from './Transform2D';
import type { Transform3D } from './Transform3D';

/** C has the component type of each spec, so each spec checks its props against its own type. */
export interface EntityBlueprint<C extends readonly Component[] = Component[]> {
  name?: string;
  tag?: string;
  parent?: Entity;
  children?: readonly EntityBlueprintInput[];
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
  body?: BodyOptions;
  collider2d?: Omit<Collider2DOptions, 'layers' | 'mask'> & ColliderLayerOptions;
  collider3d?: Omit<Collider3DOptions, 'layers' | 'mask'> & ColliderLayerOptions;
  characterBody?: CharacterBodyOptions;
  components?: { [K in keyof C]: ComponentSpec<C[K]> };
}

/** The recursive shape that spawn infers before it checks each component. */
export type EntityBlueprintInput = Omit<EntityBlueprint, 'components' | 'children'> & {
  components?: readonly { type: ComponentConstructor; props?: object }[];
  children?: readonly EntityBlueprintInput[];
};

type CheckComponent<S> = S extends { type: ComponentConstructor<infer C>; props: infer P }
  ? S & { props: { [K in keyof P]: K extends keyof ComponentProps<C> ? ComponentProps<C>[K] : never } }
  : S;

type CheckComponents<S> = S extends readonly unknown[]
  ? { [K in keyof S]: CheckComponent<S[K]> }
  : S;

type CheckChildren<S> = S extends readonly unknown[]
  ? { [K in keyof S]: CheckedEntityBlueprint<S[K]> }
  : S;

export type CheckedEntityBlueprint<B> = {
  [K in keyof B]: K extends 'components'
    ? CheckComponents<B[K]>
    : K extends 'children'
      ? CheckChildren<B[K]>
      : B[K];
};

export interface SceneAccessor {
  [queueEntityWorldPosition](
    id: number,
    position: [number, number] | [number, number, number],
  ): void;
  spawn<const B extends EntityBlueprintInput>(blueprint: B & CheckedEntityBlueprint<B>): Entity;
  spawnPrefab(path: PrefabPath, options?: PrefabSpawnOptions): Entity;
  findByName(name: string): Entity | null;
  findByTag(tag: string): Entity[];
  findAllWith<T extends Component>(ctor: ComponentClass<T>): T[];
  entityCount(): number;
}
