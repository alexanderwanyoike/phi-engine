import { runtimePostProcess } from '../runtime/RuntimePostProcess';
import type { PostProcessService } from './PostProcessService';

export const PostProcess: PostProcessService = runtimePostProcess;
