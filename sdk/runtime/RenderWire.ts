import { Mesh3D } from '../scene/Mesh3D';
import { PointLight } from '../scene/PointLight';
import { SpotLight } from '../scene/SpotLight';
import { Sprite2D } from '../scene/Sprite2D';
import { Color } from '../math/Color';
import type { EntityBlueprint } from '../scene/SceneAccessor';
import type { RuntimeEntity } from './RuntimeEntity';
import { engineData } from './internal';
import { serializeMesh3D, deserializeMesh3D } from './MeshWire';
import { spriteFromWire, spriteToWire, type SpriteWire } from './SpriteWire';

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
  };
}

export interface WireRenderData {
  sprite2d?: SpriteWire;
  mesh3d?: ReturnType<typeof serializeMesh3D>;
  point_light?: {
    color: [number, number, number, number];
    intensity: number;
    radius: number;
    shadows: boolean;
    shadow_depth_bias: number;
    shadow_normal_bias: number;
  };
  spot_light?: ReturnType<typeof serializeSpotLight>;
}

export function serializeRenderData(e: RuntimeEntity): WireRenderData {
  const { sprite2d, mesh3d, pointLight, spotLight } = e[engineData];
  const data: WireRenderData = {};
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
    };
  }
  if (spotLight) {
    data.spot_light = serializeSpotLight(spotLight);
  }
  return data;
}

export function spawnRenderData(
  entity: RuntimeEntity,
  blueprint: Pick<EntityBlueprint, 'sprite2d' | 'mesh3d' | 'pointLight' | 'spotLight'>,
): void {
  const data = entity[engineData];
  if (blueprint.sprite2d) {
    data.sprite2d = new Sprite2D(blueprint.sprite2d);
  }
  if (blueprint.mesh3d) {
    data.mesh3d = new Mesh3D(blueprint.mesh3d);
  }
  if (blueprint.pointLight) {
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
  }

  if (blueprint.spotLight) {
    data.spotLight = new SpotLight(blueprint.spotLight);
  }
}

export function hydrateRenderData(entity: RuntimeEntity, we: WireRenderData): void {
  const data = entity[engineData];
  if (we.sprite2d) data.sprite2d = spriteFromWire(we.sprite2d);
  if (we.mesh3d) data.mesh3d = deserializeMesh3D(we.mesh3d);
  if (we.point_light) {
    const pc = we.point_light.color;
    data.pointLight = new PointLight(
      new Color(pc[0], pc[1], pc[2], pc[3]),
      we.point_light.intensity,
      we.point_light.radius,
    );
    data.pointLight.shadows = we.point_light.shadows;
    data.pointLight.shadowDepthBias = we.point_light.shadow_depth_bias;
    data.pointLight.shadowNormalBias = we.point_light.shadow_normal_bias;
  }
  if (we.spot_light) {
    const {
      color,
      intensity,
      range,
      inner_angle: innerAngle,
      outer_angle: outerAngle,
      shadows,
      shadow_depth_bias: shadowDepthBias,
      shadow_normal_bias: shadowNormalBias,
    } = we.spot_light;
    data.spotLight = new SpotLight({
      color: new Color(color[0], color[1], color[2], color[3]),
      intensity,
      range,
      // Rust's f32 pi/2 rounds above the JavaScript limit.
      innerAngle: Math.min(innerAngle, Math.PI / 2),
      outerAngle: Math.min(outerAngle, Math.PI / 2),
      shadows,
      shadowDepthBias,
      shadowNormalBias,
    });
  }
}
