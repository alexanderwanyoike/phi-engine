import type { Mesh3D } from './Mesh3D';
import type { PointLight } from './PointLight';
import type { SpotLight } from './SpotLight';
import type { Sprite2D } from './Sprite2D';

/** Each data class has a type-only private member to distinguish its type. */
export type EngineData = Sprite2D | Mesh3D | PointLight | SpotLight;
