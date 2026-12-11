import type { Color } from '../math/Color';
import type { Vector2 } from '../math/Vector2';
import type { ViewLayerSelection } from './ViewLayerSelection';

export interface MainCamera2D {
  readonly position: Readonly<Vector2>;
  readonly halfHeight: number;
  readonly clearColor: Readonly<Color>;
  readonly layers: ViewLayerSelection;
}

export type Camera2DOptions = Partial<Pick<MainCamera2D, 'halfHeight' | 'layers'>>;
