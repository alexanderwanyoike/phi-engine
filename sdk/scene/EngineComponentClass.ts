import type { Mesh3D } from './Mesh3D';
import type { PointLight } from './PointLight';
import type { SpotLight } from './SpotLight';
import type { Sprite2D } from './Sprite2D';

export type EngineComponent = Sprite2D | Mesh3D | PointLight | SpotLight;

/** The class of engine data that an entity can carry. */
export type EngineComponentClass<T extends EngineComponent> = abstract new (...args: never[]) => T;
