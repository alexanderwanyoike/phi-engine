import { textureLinkFromWire, wireTextureLink, type TextureLinkWire } from '../render/TextureLink';
import { MeshSource, type MeshSourceWire } from './MeshSource';
import { Mesh3D } from '../scene/Mesh3D';
import { Color } from '../math/Color';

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
    base_color_texture:
      mesh.baseColorTexture === null ? null : wireTextureLink<'material'>(mesh.baseColorTexture),
    emissive_texture:
      mesh.emissiveTexture === null ? null : wireTextureLink<'material'>(mesh.emissiveTexture),
    texture_mapping: mesh.textureMapping,
    unlit: mesh.unlit,
  };
}

type TextureFields = 'base_color_texture' | 'emissive_texture' | 'texture_mapping';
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
    textureMapping: mesh.texture_mapping ?? 'mesh',
    unlit: mesh.unlit ?? false,
  });
  result[MeshSource] = 'mesh' in mesh ? { mesh: mesh.mesh } : { shape: mesh.shape };
  return result;
}
