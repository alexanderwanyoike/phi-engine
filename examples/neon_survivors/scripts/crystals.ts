import { Color } from 'phi-engine/math';
import type { SceneAccessor } from 'phi-engine/scene';
import { CRYSTAL_SPRITE, XpCrystal } from './XpCrystal';

/** The size of the sensor of a crystal, in world units. */
export const CRYSTAL_RADIUS = 0.25;

/**
 * Spawns a crystal of experience. `phase` moves its pulse, so near crystals do not pulse
 * together.
 */
export function spawnCrystal(
  scene: SceneAccessor,
  x: number,
  y: number,
  phase: number,
  emissive: number,
): void {
  scene.spawn({
    name: 'XpCrystal',
    tag: 'pickup',
    transform2d: { x, y },
    body: { kind: 'kinematic' },
    collider2d: {
      shape: { kind: 'circle', radius: CRYSTAL_RADIUS },
      sensor: true,
      layers: ['pickup'],
      mask: ['player'],
    },
    components: [{ type: XpCrystal, props: { phase } }],
    children: [
      {
        name: CRYSTAL_SPRITE,
        transform2d: { scaleX: 0.34, scaleY: 0.34, z: 0.15 },
        sprite2d: { color: Color.NEON_LIME, emissive, shape: 'diamond' },
      },
    ],
  });
}
