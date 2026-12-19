import { textureLinkFromWire, wireTextureLink, type TextureLinkWire } from '../render/TextureLink';
import type { MaterialTexture } from '../render/MaterialTexture';
import { MeshSource, type MeshSourceWire } from './MeshSource';
import { Mesh3D } from '../scene/Mesh3D';
import { Color } from '../math/Color';

function writeTexture(link: MaterialTexture | null) {
  return link === null ? null : wireTextureLink<'material'>(link);
}

export function serializeMesh3D(mesh: Mesh3D) {
  return {
    ...mesh[MeshSource],
    albedo: mesh.albedo.toArray(),
    metallic: mesh.metallic,
    roughness: mesh.roughness,
    emissive: mesh.emissive.toArray(),
    emissive_strength: mesh.emissiveStrength,
    alpha_mode: mesh.alphaMode,
    alpha_cutoff: mesh.alphaCutoff,
    double_sided: mesh.doubleSided,
    visible: mesh.visible,
    base_color_texture: writeTexture(mesh.baseColorTexture),
    emissive_texture: writeTexture(mesh.emissiveTexture),
    metallic_roughness_texture: writeTexture(mesh.metallicRoughnessTexture),
    occlusion_texture: writeTexture(mesh.occlusionTexture),
    occlusion_strength: mesh.occlusionStrength,
    normal_texture: writeTexture(mesh.normalTexture),
    normal_scale: mesh.normalScale,
    texture_mapping: mesh.textureMapping,
    unlit: mesh.unlit,
  };
}

type TextureFields =
  | 'base_color_texture'
  | 'emissive_texture'
  | 'metallic_roughness_texture'
  | 'occlusion_texture'
  | 'occlusion_strength'
  | 'normal_texture'
  | 'normal_scale'
  | 'texture_mapping';
type OptionalFields = TextureFields | 'unlit';
type MeshFields = ReturnType<typeof serializeMesh3D>;
export type MeshWire = MeshSourceWire &
  Omit<MeshFields, OptionalFields> &
  Partial<Pick<MeshFields, OptionalFields>>;

function readTexture(link: TextureLinkWire<'material'> | null | undefined) {
  return link === null || link === undefined ? null : textureLinkFromWire<'material'>(link);
}

export function deserializeMesh3D(mesh: MeshWire): Mesh3D {
  const result = new Mesh3D({
    albedo: new Color(...mesh.albedo),
    metallic: mesh.metallic,
    roughness: mesh.roughness,
    emissive: new Color(...mesh.emissive),
    emissiveStrength: mesh.emissive_strength,
    alphaMode: mesh.alpha_mode,
    alphaCutoff: mesh.alpha_cutoff,
    doubleSided: mesh.double_sided,
    visible: mesh.visible,
    baseColorTexture: readTexture(mesh.base_color_texture),
    emissiveTexture: readTexture(mesh.emissive_texture),
    metallicRoughnessTexture: readTexture(mesh.metallic_roughness_texture),
    occlusionTexture: readTexture(mesh.occlusion_texture),
    occlusionStrength: mesh.occlusion_strength ?? 1,
    normalTexture: readTexture(mesh.normal_texture),
    normalScale: mesh.normal_scale ?? 1,
    textureMapping: mesh.texture_mapping ?? 'mesh',
    unlit: mesh.unlit ?? false,
  });
  result[MeshSource] = 'mesh' in mesh ? { mesh: mesh.mesh } : { shape: mesh.shape };
  return result;
}
