import type { Entity } from './Entity';
import type { Transform2D } from './Transform2D';
import type { Transform3D } from './Transform3D';

export interface PrefabSpawnOptions {
  name?: string;
  tag?: string;
  parent?: Entity;
  transform2d?: Partial<Transform2D>;
  transform3d?: Partial<Transform3D>;
}
