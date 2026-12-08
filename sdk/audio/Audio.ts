import { AudioRuntime } from './AudioRuntime';
import type { AudioService } from './AudioService';

export const runtimeAudio = new AudioRuntime();
export const Audio: AudioService = runtimeAudio;
