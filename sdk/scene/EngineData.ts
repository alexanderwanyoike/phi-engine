import type { Body } from '../physics/Body';
import type { Collider2D } from '../physics/Collider2D';
import type { Collider3D } from '../physics/Collider3D';
import type { CharacterBody2D } from '../physics/CharacterBody2D';
import type { CharacterBody3D } from '../physics/CharacterBody3D';
import type { Mesh3D } from './Mesh3D';
import type { PointLight } from './PointLight';
import type { SpotLight } from './SpotLight';
import type { Sprite2D } from './Sprite2D';

/** Each data class has a type-only private member to distinguish its type. */
export type EngineData =
  | Sprite2D
  | Mesh3D
  | PointLight
  | SpotLight
  | Body
  | Collider2D
  | Collider3D
  | CharacterBody2D
  | CharacterBody3D;
