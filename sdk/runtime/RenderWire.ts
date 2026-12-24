import { TextureCamera2D } from '../render/TextureCamera2D';
import { TextureCamera3D } from '../render/TextureCamera3D';
import { ViewLayer } from '../render/ViewLayer';
import type { ViewLayerName } from '../render/ViewLayerName';
import type { ViewLayerSelection } from '../render/ViewLayerSelection';
import {
  textureCamera2dFromWire,
  textureCamera2dToWire,
  textureCamera3dFromWire,
  textureCamera3dToWire,
  type TextureCamera2DWire,
  type TextureCamera3DWire,
} from './TextureCameraWire';
import { Mesh3D } from '../scene/Mesh3D';
import { PointLight } from '../scene/PointLight';
import { SpotLight } from '../scene/SpotLight';
import { Sprite2D } from '../scene/Sprite2D';
import { Color } from '../math/Color';
import type { EntityBlueprint } from '../scene/SceneAccessor';
import { applyWireParts, keepHeldObject, type WirePart } from './applyWireParts';
import type { RuntimeEntity } from './RuntimeEntity';
import { engineData } from './internal';
import type { WireDataKey } from './WireEntityUpdate';
import { serializeMesh3D, deserializeMesh3D, type MeshWire } from './MeshWire';
import { spriteFromWire, spriteToWire, type SpriteWire } from './SpriteWire';
import { checkOptions } from './checkOptions';

type PointLightOptions = NonNullable<EntityBlueprint['pointLight']>;

const PointLightFields = Object.keys({
  color: true,
  intensity: true,
  radius: true,
  shadows: true,
  shadowDepthBias: true,
  shadowNormalBias: true,
  shadowCasterLayers: true,
} satisfies Record<keyof PointLightOptions, true>);

const ViewLayerFields = Object.keys({ name: true } satisfies Record<
  keyof NonNullable<EntityBlueprint['viewLayer']>,
  true
>);

function serializeSpotLight(light: SpotLight) {
  return {
    color: light.color.toArray(),
    intensity: light.intensity,
    range: light.range,
    inner_angle: light.innerAngle,
    outer_angle: light.outerAngle,
    shadows: light.shadows,
    shadow_depth_bias: light.shadowDepthBias,
    shadow_normal_bias: light.shadowNormalBias,
    shadow_caster_layers: light.shadowCasterLayers,
  };
}

// Rust leaves out `shadow_caster_layers` of a light when the light has all layers.
export interface WireRenderData {
  texture_camera2d?: TextureCamera2DWire;
  texture_camera3d?: TextureCamera3DWire;
  view_layer?: ViewLayerName;
  sprite2d?: SpriteWire;
  mesh3d?: MeshWire;
  point_light?: {
    color: [number, number, number, number];
    intensity: number;
    radius: number;
    shadows: boolean;
    shadow_depth_bias: number;
    shadow_normal_bias: number;
    shadow_caster_layers?: ViewLayerSelection;
  };
  spot_light?: Omit<ReturnType<typeof serializeSpotLight>, 'shadow_caster_layers'> & {
    shadow_caster_layers?: ViewLayerSelection;
  };
}

export function serializeRenderData(e: RuntimeEntity): WireRenderData {
  const { textureCamera2d, textureCamera3d, viewLayer, sprite2d, mesh3d, pointLight, spotLight } =
    e[engineData];
  const data: WireRenderData = {};
  if (textureCamera2d) data.texture_camera2d = textureCamera2dToWire(textureCamera2d);
  if (textureCamera3d) data.texture_camera3d = textureCamera3dToWire(textureCamera3d);
  if (viewLayer) data.view_layer = viewLayer.name;
  if (sprite2d) data.sprite2d = spriteToWire(sprite2d);
  if (mesh3d) data.mesh3d = serializeMesh3D(mesh3d);
  if (pointLight) {
    data.point_light = {
      color: pointLight.color.toArray(),
      intensity: pointLight.intensity,
      radius: pointLight.radius,
      shadows: pointLight.shadows,
      shadow_depth_bias: pointLight.shadowDepthBias,
      shadow_normal_bias: pointLight.shadowNormalBias,
      shadow_caster_layers: pointLight.shadowCasterLayers,
    };
  }
  if (spotLight) {
    data.spot_light = serializeSpotLight(spotLight);
  }
  return data;
}

export function spawnRenderData(
  entity: RuntimeEntity,
  blueprint: Pick<
    EntityBlueprint,
    | 'sprite2d'
    | 'mesh3d'
    | 'pointLight'
    | 'spotLight'
    | 'textureCamera2d'
    | 'textureCamera3d'
    | 'viewLayer'
  >,
): void {
  const data = entity[engineData];
  if (blueprint.textureCamera2d !== undefined)
    data.textureCamera2d = new TextureCamera2D(blueprint.textureCamera2d);
  if (blueprint.textureCamera3d !== undefined)
    data.textureCamera3d = new TextureCamera3D(blueprint.textureCamera3d);
  if (blueprint.viewLayer !== undefined) {
    checkOptions('ViewLayer', blueprint.viewLayer, ViewLayerFields, "{ name: 'default' }");
    data.viewLayer = new ViewLayer(blueprint.viewLayer.name);
  }
  if (blueprint.sprite2d !== undefined) {
    data.sprite2d = new Sprite2D(blueprint.sprite2d);
  }
  if (blueprint.mesh3d !== undefined) {
    data.mesh3d = new Mesh3D(blueprint.mesh3d);
  }
  if (blueprint.pointLight !== undefined) {
    checkOptions(
      'PointLight',
      blueprint.pointLight,
      PointLightFields,
      '{ color: Color.White, intensity: 8, radius: 14 }',
    );
    data.pointLight = new PointLight(
      blueprint.pointLight.color,
      blueprint.pointLight.intensity,
      blueprint.pointLight.radius,
    );
    data.pointLight.shadows = blueprint.pointLight.shadows ?? data.pointLight.shadows;
    data.pointLight.shadowDepthBias =
      blueprint.pointLight.shadowDepthBias ?? data.pointLight.shadowDepthBias;
    data.pointLight.shadowNormalBias =
      blueprint.pointLight.shadowNormalBias ?? data.pointLight.shadowNormalBias;
    data.pointLight.shadowCasterLayers =
      blueprint.pointLight.shadowCasterLayers ?? data.pointLight.shadowCasterLayers;
  }

  if (blueprint.spotLight !== undefined) {
    data.spotLight = new SpotLight(blueprint.spotLight);
  }
}

type RenderValues = Pick<
  RuntimeEntity[typeof engineData],
  | 'textureCamera2d'
  | 'textureCamera3d'
  | 'viewLayer'
  | 'sprite2d'
  | 'mesh3d'
  | 'pointLight'
  | 'spotLight'
>;

function pointLightFromWire(wire: NonNullable<WireRenderData['point_light']>): PointLight {
  const pc = wire.color;
  const light = new PointLight(new Color(pc[0], pc[1], pc[2], pc[3]), wire.intensity, wire.radius);
  light.shadows = wire.shadows;
  light.shadowDepthBias = wire.shadow_depth_bias;
  light.shadowNormalBias = wire.shadow_normal_bias;
  light.shadowCasterLayers = wire.shadow_caster_layers ?? 'all';
  return light;
}

function spotLightFromWire(wire: NonNullable<WireRenderData['spot_light']>): SpotLight {
  const {
    color,
    intensity,
    range,
    inner_angle: innerAngle,
    outer_angle: outerAngle,
    shadows,
    shadow_depth_bias: shadowDepthBias,
    shadow_normal_bias: shadowNormalBias,
    shadow_caster_layers: shadowCasterLayers,
  } = wire;
  return new SpotLight({
    color: new Color(color[0], color[1], color[2], color[3]),
    intensity,
    range,
    // Rust's f32 pi/2 rounds above the JavaScript limit.
    innerAngle: Math.min(innerAngle, Math.PI / 2),
    outerAngle: Math.min(outerAngle, Math.PI / 2),
    shadows,
    shadowDepthBias,
    shadowNormalBias,
    shadowCasterLayers,
  });
}

const renderReaders: { [F in keyof RenderValues]: (we: WireRenderData) => RenderValues[F] } = {
  textureCamera2d: (we) =>
    we.texture_camera2d ? textureCamera2dFromWire(we.texture_camera2d) : null,
  textureCamera3d: (we) =>
    we.texture_camera3d ? textureCamera3dFromWire(we.texture_camera3d) : null,
  viewLayer: (we) => (we.view_layer !== undefined ? new ViewLayer(we.view_layer) : null),
  sprite2d: (we) => (we.sprite2d ? spriteFromWire(we.sprite2d) : null),
  mesh3d: (we) => (we.mesh3d ? deserializeMesh3D(we.mesh3d) : null),
  pointLight: (we) => (we.point_light ? pointLightFromWire(we.point_light) : null),
  spotLight: (we) => (we.spot_light ? spotLightFromWire(we.spot_light) : null),
};

function renderPart<K extends keyof RenderValues>(field: K): WirePart<WireRenderData> {
  return (entity, we) => {
    const data: RenderValues = entity[engineData];
    data[field] = keepHeldObject(data[field], renderReaders[field](we), Object.assign);
  };
}

const renderParts: Partial<Record<WireDataKey, WirePart<WireRenderData>>> = {
  texture_camera2d: renderPart('textureCamera2d'),
  texture_camera3d: renderPart('textureCamera3d'),
  view_layer: renderPart('viewLayer'),
  sprite2d: renderPart('sprite2d'),
  mesh3d: renderPart('mesh3d'),
  point_light: renderPart('pointLight'),
  spot_light: renderPart('spotLight'),
};

const renderKeys = Object.keys(renderParts) as WireDataKey[];

/**
 * Gives a new entity its render values, as `applyWireParts` says. A refused part stays `null`, so
 * one bad value does not stop the phases.
 */
export function hydrateRenderData(
  entity: RuntimeEntity,
  we: WireRenderData,
  refused: string[],
): void {
  applyWireParts(
    entity,
    we,
    renderKeys,
    renderParts,
    refused,
    (refusedEntity, key, reason) =>
      `Entity ${refusedEntity.id} has no ${key} in the scripts, because its value from Rust is not valid: ${reason}`,
  );
}

/** Gives the entity the render values of the keys from Rust, as `applyWireParts` says. */
export function applyRenderChanges(
  entity: RuntimeEntity,
  we: WireRenderData,
  keys: readonly WireDataKey[],
  refused: string[],
): WireDataKey[] {
  return applyWireParts(entity, we, keys, renderParts, refused);
}
