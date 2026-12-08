import { RuntimeTime } from './RuntimeTime';
import type { TimeService } from './TimeService';

export const runtimeTime = new RuntimeTime();

export const Time: TimeService = runtimeTime;
