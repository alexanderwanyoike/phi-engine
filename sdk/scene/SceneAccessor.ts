import type { TextureCamera2DOptions } from '../render/TextureCamera2DOptions';
import type { TextureCamera3DOptions } from '../render/TextureCamera3DOptions';
import type { ViewLayer } from '../render/ViewLayer';
import type { BlueprintParticles } from '../particles/BlueprintParticles';
import type { BodyOptions } from '../physics/BodyOptions';
import type { Collider2DOptions } from '../physics/Collider2D';
import type { Collider3DOptions } from '../physics/Collider3D';
import type { CharacterBodyOptions } from '../physics/CharacterBodyOptions';
import type { Joint2DOptions, Joint3DOptions } from '../physics/JointOptions';
import { queueEntityWorldPosition } from '../runtime/internal';
import type { Component, ComponentClass, ComponentConstructor, ComponentSpec } from './Component';
import type { Entity } from './Entity';
import type { ComponentProps } from './ComponentProps';
import type { Mesh3DOptions } from './Mesh3DOptions';
import type { PrefabPath } from './PrefabPath';
import type { PrefabSpawnOptions } from './PrefabSpawnOptions';
import type { PointLight } from './PointLight';
import type { Sprite2DOptions } from './Sprite2D';
import type { SpotLightOptions } from './SpotLight';
import type { Transform2D, Transform2DOptions } from './Transform2D';
import type { Transform3D, Transform3DOptions } from './Transform3D';

/** C has the component type of each spec, so each spec checks its props against its own type. */
export interface EntityBlueprint<C extends readonly Component[] = Component[]> {
  name?: string;
  tag?: string;
  /** `Entity.visible` of the new entity. The default is true. */
  visible?: boolean;
  parent?: Entity;
  children?: readonly EntityBlueprintInput[];
  transform2d?: Transform2DOptions;
  sprite2d?: Sprite2DOptions;
  textureCamera2d?: TextureCamera2DOptions;
  textureCamera3d?: TextureCamera3DOptions;
  viewLayer?: Pick<ViewLayer, 'name'>;
  transform3d?: Transform3DOptions;
  mesh3d?: Mesh3DOptions;
  pointLight?: Pick<PointLight, 'color' | 'intensity' | 'radius'> &
    Partial<
      Pick<PointLight, 'shadows' | 'shadowDepthBias' | 'shadowNormalBias' | 'shadowCasterLayers'>
    >;
  spotLight?: SpotLightOptions;
  body?: BodyOptions;
  collider2d?: Collider2DOptions;
  collider3d?: Collider3DOptions;
  characterBody?: CharacterBodyOptions;
  /** Joins the body to the nearest body above it. `Joint2DOptions` are for a 2D body. */
  joint?: Joint2DOptions | Joint3DOptions;
  particles?: BlueprintParticles;
  components?: { [K in keyof C]: ComponentSpec<C[K]> };
}

/** The recursive shape that spawn infers before it checks each component. */
export type EntityBlueprintInput = Omit<EntityBlueprint, 'components' | 'children'> & {
  components?: readonly { type: ComponentConstructor; props?: object }[];
  children?: readonly EntityBlueprintInput[];
};

type CheckComponent<S> = S extends { type: ComponentConstructor<infer C>; props: infer P }
  ? S & {
      props: { [K in keyof P]: K extends keyof ComponentProps<C> ? ComponentProps<C>[K] : never };
    }
  : S;

type CheckComponents<S> = S extends readonly unknown[]
  ? { [K in keyof S]: CheckComponent<S[K]> }
  : S;

type CheckChildren<S> = S extends readonly unknown[]
  ? { [K in keyof S]: CheckedEntityBlueprint<S[K]> }
  : S;

type CheckTransform<T, Options> = T extends Transform2D | Transform3D
  ? T
  : T extends object
    ? { [K in keyof T]: K extends keyof Options ? T[K] : never }
    : T;

type KeysOfEach<U> = U extends unknown ? keyof U : never;

/** Each kind of joint has its own options, so `kind` selects the fields that a joint can have. */
type CheckJoint<J> = J extends { kind: infer K }
  ? {
      [F in keyof J]: F extends KeysOfEach<Extract<Joint2DOptions | Joint3DOptions, { kind: K }>>
        ? J[F]
        : never;
    }
  : J;

export type CheckedEntityBlueprint<B> = {
  [K in keyof B]: K extends 'components'
    ? CheckComponents<B[K]>
    : K extends 'children'
      ? CheckChildren<B[K]>
      : K extends 'transform2d'
        ? CheckTransform<B[K], Transform2DOptions>
        : K extends 'transform3d'
          ? CheckTransform<B[K], Transform3DOptions>
          : K extends 'joint'
            ? CheckJoint<B[K]>
            : B[K];
};

export interface SceneAccessor {
  [queueEntityWorldPosition](
    id: number,
    position: [number, number] | [number, number, number],
  ): void;
  spawn<const B extends EntityBlueprintInput>(blueprint: B & CheckedEntityBlueprint<B>): Entity;
  /** Places a ready prefab. Preload a prefab with model nodes before this call. */
  spawnPrefab(path: PrefabPath, options?: PrefabSpawnOptions): Entity;
  findByName(name: string): Entity | null;
  findByTag(tag: string): Entity[];
  findAllWith<T extends Component>(ctor: ComponentClass<T>): T[];
  entityCount(): number;
}
