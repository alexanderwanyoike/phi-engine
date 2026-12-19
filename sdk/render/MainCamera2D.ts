import type { Vector2 } from '../math/Vector2';
import type { CameraClear } from './CameraClear';
import type { ViewLayerSelection } from './ViewLayerSelection';

export interface MainCamera2D {
  readonly position: Readonly<Vector2>;
  readonly halfHeight: number;
  readonly clear: CameraClear;
  readonly layers: ViewLayerSelection;
}
