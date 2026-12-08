export interface PostProcessService {
  set(patch: { bloomIntensity?: number; saturation?: number; exposure?: number }): void;
}
