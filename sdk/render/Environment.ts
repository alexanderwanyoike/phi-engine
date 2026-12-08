import type { EnvironmentService } from './EnvironmentService';
import { RuntimeEnvironmentService } from './RuntimeEnvironmentService';

export const runtimeEnvironment = new RuntimeEnvironmentService();

export const Environment: EnvironmentService = {
  set: (patch) => runtimeEnvironment.set(patch),
};
