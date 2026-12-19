import type { ImagePath } from '../assets/ImagePath';
import type { Vector3 } from '../math/Vector3';
import type { ImageFilter } from '../scene/ImageFilter';
import type { EmissionShape } from './EmissionShape';
import type { LifeValue } from './LifeValue';
import type { ParticleBlend } from './ParticleBlend';
import type { ParticleBurst } from './ParticleBurst';
import type { ParticleCurve } from './ParticleCurve';
import type { ParticleDraw } from './ParticleDraw';
import type { ParticleFlipbook } from './ParticleFlipbook';
import type { ParticleGradient } from './ParticleGradient';
import type { ParticleRange } from './ParticleRange';
import type { ParticleShape } from './ParticleShape';
import type { ParticleSpace } from './ParticleSpace';

/**
 * The values of one emitter for one entity, over the effect file. Each field of the file except
 * `name` and `emitting`. Times are in seconds and sizes in world units.
 */
export interface EmitterPatch {
  max?: number;
  rate?: number;
  ratePerUnit?: number;
  bursts?: readonly ParticleBurst[];
  duration?: number;
  loop?: boolean;
  prewarm?: number;
  lifetime?: ParticleRange;
  emissionShape?: EmissionShape;
  axis?: Vector3;
  direction?: Vector3;
  spreadDegrees?: number;
  speed?: ParticleRange;
  inheritVelocity?: number;
  gravity?: Vector3;
  drag?: number;
  radialAcceleration?: number;
  tangentialAcceleration?: number;
  size?: LifeValue;
  rotationDegrees?: ParticleRange;
  spinDegrees?: LifeValue;
  color?: ParticleGradient;
  alpha?: ParticleCurve;
  emissive?: number;
  draw?: ParticleDraw;
  image?: ImagePath;
  shape?: ParticleShape;
  filter?: ImageFilter;
  flipbook?: ParticleFlipbook;
  blend?: ParticleBlend;
  space?: ParticleSpace;
  softDistance?: number;
}
