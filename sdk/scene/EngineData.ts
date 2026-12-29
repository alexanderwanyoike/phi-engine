import type { TextureCamera2D } from '../render/TextureCamera2D';
import type { TextureCamera3D } from '../render/TextureCamera3D';
import type { ViewLayer } from '../render/ViewLayer';
import type { Body2D } from '../physics/Body2D';
import type { Body3D } from '../physics/Body3D';
import type { Collider2D } from '../physics/Collider2D';
import type { Collider3D } from '../physics/Collider3D';
import type { CharacterBody2D } from '../physics/CharacterBody2D';
import type { CharacterBody3D } from '../physics/CharacterBody3D';
import type { Joint2D } from '../physics/Joint2D';
import type { Joint3D } from '../physics/Joint3D';
import type { Mesh3D } from './Mesh3D';
import type { PointLight } from './PointLight';
import type { SpotLight } from './SpotLight';
import type { Sprite2D } from './Sprite2D';

/** Each data class has a type-only private member to distinguish its type. */
export type EngineData =
  | TextureCamera2D
  | TextureCamera3D
  | ViewLayer
  | Sprite2D
  | Mesh3D
  | PointLight
  | SpotLight
  | Body2D
  | Body3D
  | Collider2D
  | Collider3D
  | CharacterBody2D
  | CharacterBody3D
  | Joint2D
  | Joint3D;
