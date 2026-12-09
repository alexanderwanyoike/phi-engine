import type { Entity } from '../scene/Entity';
import type { ShadowMarkerPatch } from '../scene/ShadowMarkerPatch';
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

  /** True adds a shadow marker. False removes it. Omit a marker to keep its state. */
  setShadowMarkers(entity: Entity, patch: ShadowMarkerPatch): void {
    if (!entity?.isAlive) {
      const value = entity?.id ?? 'no entity ID';
      throw new Error(
        `Scene.setShadowMarkers needs a live entity, such as this.entity. It got ${value}.`,
      );
    }
    if (!patch || typeof patch !== 'object' || Array.isArray(patch)) {
      throw new TypeError(
        `Scene.setShadowMarkers needs an object such as { notShadowCaster: true }. It got ${String(patch)}.`,
      );
    }
    const markers = { ...patch };
    for (const [key, value] of Object.entries(markers)) {
      if (
        (key !== 'notShadowCaster' && key !== 'notShadowReceiver') ||
        (value !== undefined && typeof value !== 'boolean')
      ) {
        throw new TypeError(
          `Scene.setShadowMarkers needs a boolean field such as { notShadowCaster: true }. It got ${key}: ${String(value)}.`,
        );
      }
    }
    this.bus?.setShadowMarkers(entity.id, markers);
  }
}

export const runtimeScene = new RuntimeScene();
