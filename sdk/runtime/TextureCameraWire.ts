import { Color } from '../math/Color';
import { Vector3 } from '../math/Vector3';
import { TextureCamera2D } from '../render/TextureCamera2D';
import { TextureCamera3D } from '../render/TextureCamera3D';
import type { RenderTextureName } from '../render/RenderTextureName';
import type { ViewLayerSelection } from '../render/ViewLayerSelection';

type ColorWire = Pick<Color, 'r' | 'g' | 'b' | 'a'>;

interface CameraFields {
  target: RenderTextureName;
  order: number;
  active: boolean;
  layers?: ViewLayerSelection;
}

export interface TextureCamera2DWire extends CameraFields {
  half_height: number;
  clear_color: ColorWire;
}

export interface TextureCamera3DWire extends CameraFields {
  fov_y_degrees: number;
  near: number;
  far: number;
  clear: 'sky' | { color: ColorWire };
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

function colorFromWire(color: ColorWire): Color {
  return new Color(color.r, color.g, color.b, color.a);
}

export function textureCamera2dToWire(camera: TextureCamera2D): TextureCamera2DWire {
  return { ...fields(camera), half_height: camera.halfHeight, clear_color: camera.clearColor };
}

export function textureCamera2dFromWire(wire: TextureCamera2DWire): TextureCamera2D {
  return new TextureCamera2D({
    ...fieldsFromWire(wire),
    halfHeight: wire.half_height,
    clearColor: colorFromWire(wire.clear_color),
  });
}

export function textureCamera3dToWire(camera: TextureCamera3D): TextureCamera3DWire {
  const { clear, clipPlane } = camera;
  return {
    ...fields(camera),
    fov_y_degrees: camera.fovDegrees,
    near: camera.near,
    far: camera.far,
    clear: clear === 'sky' ? clear : { color: clear },
    clip_plane: clipPlane
      ? { point: clipPlane.point.toArray(), normal: clipPlane.normal.toArray() }
      : null,
  };
}

export function textureCamera3dFromWire(wire: TextureCamera3DWire): TextureCamera3D {
  return new TextureCamera3D({
    ...fieldsFromWire(wire),
    fovDegrees: wire.fov_y_degrees,
    clear: wire.clear === 'sky' ? wire.clear : colorFromWire(wire.clear.color),
    clipPlane: wire.clip_plane
      ? {
          point: new Vector3(...wire.clip_plane.point),
          normal: new Vector3(...wire.clip_plane.normal),
        }
      : null,
  });
}
