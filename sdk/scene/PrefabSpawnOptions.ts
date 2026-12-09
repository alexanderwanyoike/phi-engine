import type { Entity } from './Entity';
import type { Transform2DOptions } from './Transform2D';
import type { Transform3DOptions } from './Transform3D';

export interface PrefabSpawnOptions {
  name?: string;
  tag?: string;
  parent?: Entity;
  transform2d?: Transform2DOptions;
  transform3d?: Transform3DOptions;
}
