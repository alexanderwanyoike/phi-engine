import type { PostProcessPatch } from './PostProcessPatch';

export interface PostProcessService {
  set(patch: PostProcessPatch): void;
}
