import type { MainCamera2D } from './MainCamera2D';

export type Camera2DOptions = Partial<Pick<MainCamera2D, 'halfHeight' | 'layers'>>;
