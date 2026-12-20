import type { MeshPath } from '../assets/MeshPath';
import type { Mesh3D, MeshShape3D } from './Mesh3D';

export type Mesh3DOptions = Partial<
  Pick<
    Mesh3D,
    | 'albedo'
    | 'metallic'
    | 'roughness'
    | 'emissive'
    | 'emissiveStrength'
    | 'alphaMode'
    | 'alphaCutoff'
    | 'doubleSided'
    | 'visible'
    | 'baseColorTexture'
    | 'emissiveTexture'
    | 'textureMapping'
    | 'unlit'
    | 'metallicRoughnessTexture'
    | 'occlusionTexture'
    | 'occlusionStrength'
    | 'normalTexture'
    | 'normalScale'
  >
> &
  ({ shape?: MeshShape3D; mesh?: never } | { mesh: MeshPath; shape?: never });
