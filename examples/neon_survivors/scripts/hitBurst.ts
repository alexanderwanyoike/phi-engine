import type { Color } from 'phi-engine/math';
import type { SceneAccessor } from 'phi-engine/scene';

/** Spawns a ring and `shardCount` shards in `color`. The entity goes when the effect ends. */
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
      effect: 'assets/effects/hit-burst.vfx',
      tint: color,
      despawnWhenDone: true,
      emitters: { shards: { bursts: [{ time: 0, count: shardCount }] } },
    },
  });
}
