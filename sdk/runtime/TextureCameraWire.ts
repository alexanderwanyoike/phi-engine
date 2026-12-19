import { Color } from '../math/Color';
import { Vector3 } from '../math/Vector3';
import type { CameraClear } from '../render/CameraClear';
import { TextureCamera2D } from '../render/TextureCamera2D';
import { TextureCamera3D } from '../render/TextureCamera3D';
import type { RenderTextureName } from '../render/RenderTextureName';
import type { ViewLayerSelection } from '../render/ViewLayerSelection';

type ColorWire = Pick<Color, 'r' | 'g' | 'b' | 'a'>;

type ClearWire = 'sky' | { color: ColorWire };

interface CameraFields {
  target: RenderTextureName;
  order: number;
  active: boolean;
  layers?: ViewLayerSelection;
}

export interface TextureCamera2DWire extends CameraFields {
  half_height: number;
  clear: ClearWire;
}

export interface TextureCamera3DWire extends CameraFields {
  fov_y_degrees: number;
  near: number;
  far: number;
  clear: ClearWire;
  clip_plane?: { point: [number, number, number]; normal: [number, number, number] } | null;
}

function fields(camera: TextureCamera2D | TextureCamera3D): CameraFields {
  return {
    target: camera.target,
    order: camera.order,
    active: camera.active,
    layers: camera.layers,
  };
}

function fieldsFromWire(wire: CameraFields): CameraFields {
  return { target: wire.target, order: wire.order, active: wire.active, layers: wire.layers };
}

function clearToWire(clear: CameraClear): ClearWire {
  return clear === 'sky' ? clear : { color: clear };
}

function clearFromWire(clear: ClearWire): CameraClear {
  return clear === 'sky'
    ? clear
    : new Color(clear.color.r, clear.color.g, clear.color.b, clear.color.a);
}

export function textureCamera2dToWire(camera: TextureCamera2D): TextureCamera2DWire {
  return { ...fields(camera), half_height: camera.halfHeight, clear: clearToWire(camera.clear) };
}

export function textureCamera2dFromWire(wire: TextureCamera2DWire): TextureCamera2D {
  return new TextureCamera2D({
    ...fieldsFromWire(wire),
    halfHeight: wire.half_height,
    clear: clearFromWire(wire.clear),
  });
}

export function textureCamera3dToWire(camera: TextureCamera3D): TextureCamera3DWire {
  const { clear, clipPlane } = camera;
  return {
    ...fields(camera),
    fov_y_degrees: camera.fovDegrees,
    near: camera.near,
    far: camera.far,
    clear: clearToWire(clear),
    clip_plane: clipPlane
      ? { point: clipPlane.point.toArray(), normal: clipPlane.normal.toArray() }
      : null,
  };
}

export function textureCamera3dFromWire(wire: TextureCamera3DWire): TextureCamera3D {
  return new TextureCamera3D({
    ...fieldsFromWire(wire),
    fovDegrees: wire.fov_y_degrees,
    clear: clearFromWire(wire.clear),
    clipPlane: wire.clip_plane
      ? {
          point: new Vector3(...wire.clip_plane.point),
          normal: new Vector3(...wire.clip_plane.normal),
        }
      : null,
  });
}
