import { Color } from '../math/Color';
import { Vector2 } from '../math/Vector2';
import { Vector3 } from '../math/Vector3';
import type { MainCamera2D } from '../render/MainCamera2D';
import type { MainCamera3D } from '../render/MainCamera3D';
import type { ViewLayerSelection } from '../render/ViewLayerSelection';

interface Camera2DWire {
  position: [number, number];
  half_height: number;
  clear: 'sky' | { color: Pick<Color, 'r' | 'g' | 'b' | 'a'> };
  layers?: ViewLayerSelection;
}

interface Camera3DWire {
  position: [number, number, number];
  target: [number, number, number];
  up: [number, number, number];
  fov_y_degrees: number;
  near: number;
  far: number;
  layers?: ViewLayerSelection;
}

export interface MainViewsWire {
  limits: { min_half_height: number; min_fov: number; max_fov: number };
  camera2d: Camera2DWire;
  camera3d: Camera3DWire;
  view_layers: readonly string[];
  render_textures: readonly string[];
}

function frozenLayers(layers: ViewLayerSelection | undefined): ViewLayerSelection {
  return layers === undefined || layers === 'all' ? 'all' : Object.freeze([...layers]);
}

export function main2DFromWire(wire: Camera2DWire): MainCamera2D {
  const { clear } = wire;
  return Object.freeze({
    position: Object.freeze(new Vector2(...wire.position)),
    halfHeight: wire.half_height,
    clear:
      clear === 'sky'
        ? clear
        : Object.freeze(new Color(clear.color.r, clear.color.g, clear.color.b, clear.color.a)),
    layers: frozenLayers(wire.layers),
  });
}

export function main3DFromWire(wire: Camera3DWire): MainCamera3D {
  return Object.freeze({
    position: Object.freeze(new Vector3(...wire.position)),
    target: Object.freeze(new Vector3(...wire.target)),
    up: Object.freeze(new Vector3(...wire.up)),
    fovDegrees: wire.fov_y_degrees,
    near: wire.near,
    far: wire.far,
    layers: frozenLayers(wire.layers),
  });
}
