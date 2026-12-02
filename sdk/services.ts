import { AudioService } from './AudioService';
import { CameraService } from './CameraService';
import { HudService } from './HudService';
import { InputService } from './InputService';
import { PostProcessService } from './PostProcessService';
import { TimeService } from './TimeService';

export const Input = new InputService();
export const Time = new TimeService();
export const Audio = new AudioService();
export const Camera = new CameraService();
export const Hud = new HudService();
export const PostProcess = new PostProcessService();
