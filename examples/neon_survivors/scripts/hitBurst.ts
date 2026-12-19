import type { Color } from 'phi-engine/math';
import type { SceneAccessor } from 'phi-engine/scene';

/** Preload it before play, so the first hit does not wait for the file and its images. */
export const HIT_BURST = 'assets/effects/hit-burst.vfx';

/**
 * Spawns a ring and `shardCount` shards in `color`, half diamonds and half circles. The entity
 * goes when the effect ends.
 */
export function spawnHitBurst(
  scene: SceneAccessor,
  x: number,
  y: number,
  color: Color,
  shardCount: number,
): void {
  scene.spawn({
    name: 'HitBurst',
    transform2d: { x, y, z: 0.5 },
    particles: {
      effect: HIT_BURST,
      tint: color,
      despawnWhenDone: true,
      emitters: {
        diamonds: { bursts: [{ time: 0, count: Math.ceil(shardCount / 2) }] },
        circles: { bursts: [{ time: 0, count: Math.floor(shardCount / 2) }] },
      },
    },
  });
}
