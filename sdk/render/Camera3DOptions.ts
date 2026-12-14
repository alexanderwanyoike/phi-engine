import type { MainCamera3D } from './MainCamera3D';

export type Camera3DOptions = Partial<Pick<MainCamera3D, 'fovDegrees' | 'layers'>>;
