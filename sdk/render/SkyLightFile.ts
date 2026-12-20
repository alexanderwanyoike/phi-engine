import type { CubeMapPath } from '../assets/CubeMapPath';

/** The prefiltered cubes of the sky light, as the glTF IBL Sampler writes them. */
export interface SkyLightFile {
  diffuse: CubeMapPath;
  specular: CubeMapPath;
}
