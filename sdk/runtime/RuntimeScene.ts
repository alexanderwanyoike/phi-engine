import type { SceneService } from '../scene/SceneService';
import type { EngineOutputBus } from './EngineOutputBus';
import type { ScenePath } from '../scene/ScenePath';

export class RuntimeScene implements SceneService {
  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  change(path: ScenePath): void {
    this.bus?.changeScene(path);
  }
}

export const runtimeScene = new RuntimeScene();
