import type { Vector3 } from '../math/Vector3';
import type { ViewLayerSelection } from './ViewLayerSelection';

export interface MainCamera3D {
  readonly position: Readonly<Vector3>;
  readonly target: Readonly<Vector3>;
  readonly up: Readonly<Vector3>;
  readonly fovDegrees: number;
  readonly near: number;
  readonly far: number;
  readonly layers: ViewLayerSelection;
}

export type Camera3DOptions = Partial<Pick<MainCamera3D, 'fovDegrees' | 'layers'>>;
