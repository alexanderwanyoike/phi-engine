import { Color } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { EnergyShard } from './EnergyShard';
import { PatrolSentinel } from './PatrolSentinel';

export class ArenaManager extends Component {
  public arenaHalfSize = 13.5;

  public shardCount = 6;

  public sentinelCount = 4;

  override onStart(): void {
    // 1. Architectural perimeter monolith pillars with warm beacon caps
    const corners: [number, number][] = [
      [-12.5, -12.5],
      [12.5, -12.5],
      [-12.5, 12.5],
      [12.5, 12.5],
      [0.0, -13.0],
      [-13.0, 0.0],
      [13.0, 0.0],
    ];
    for (let i = 0; i < corners.length; i += 1) {
      const [x, z] = corners[i];
      const h = i < 4 ? 5.2 : 3.6;
      this.scene.spawn({
        name: `Pillar_${i}`,
        tag: 'scenery',
        transform3d: { x, y: h * 0.5, z, scaleX: 1.1, scaleY: h, scaleZ: 1.1 },
        mesh3d: { shape: 'cube', albedo: Color.SLATE_METAL, metallic: 0.78, roughness: 0.26 },
      });
      const capColor = i % 2 === 0 ? Color.NEON_CYAN : Color.NEON_GOLD;
      this.scene.spawn({
        name: `PillarCap_${i}`,
        tag: 'scenery',
        transform3d: { x, y: h + 0.25, z, scaleX: 0.72, scaleY: 0.3, scaleZ: 0.72 },
        mesh3d: { shape: 'cube', albedo: capColor, emissive: capColor, emissiveStrength: 2.2 },
      });
    }

    // 2. Collectible glowing Energy Shards
    for (let i = 0; i < this.shardCount; i += 1) {
      const a = (i / this.shardCount) * Math.PI * 2 + 0.4;
      const dist = 5.5 + (i % 2) * 3.2;
      const x = Math.cos(a) * dist;
      const z = Math.sin(a) * dist - 1.5;
      const color = i % 2 === 0 ? Color.NEON_LIME : Color.NEON_GOLD;
      this.scene.spawn({
        name: `EnergyShard_${i}`,
        tag: 'shard',
        transform3d: { x, y: 1.5, z, scaleX: 0.9, scaleY: 1.4, scaleZ: 0.9 },
        mesh3d: { shape: 'pyramid', albedo: color, emissive: color, emissiveStrength: 2.4 },
        pointLight: { color, intensity: 10.0, radius: 12.0 },
        components: [{ type: EnergyShard, props: { baseY: 1.5, phase: i * 1.1, points: 10 } }],
      });
    }

    // 3. Patrolling 3D Sentinel Hazards (jump over or dodge!)
    const lanes: [number, number, number, number, number][] = [
      [0.0, -5.5, 1.0, 0.0, 8.5],
      [0.0, -0.5, -1.0, 0.0, 7.5],
      [-5.5, -3.0, 0.0, 1.0, 6.5],
      [5.5, -3.0, 0.0, -1.0, 6.5],
    ];
    for (let i = 0; i < Math.min(this.sentinelCount, lanes.length); i += 1) {
      const [ox, oz, ax, az, range] = lanes[i];
      this.scene.spawn({
        name: `Sentinel_${i}`,
        tag: 'hazard',
        transform3d: { x: ox, y: 1.25, z: oz, scaleX: 1.15, scaleY: 2.4, scaleZ: 1.15 },
        mesh3d: {
          shape: 'cylinder',
          albedo: Color.DANGER_RED,
          metallic: 0.65,
          roughness: 0.24,
          emissive: Color.NEON_MAGENTA,
          emissiveStrength: 2.1,
        },
        pointLight: { color: Color.NEON_MAGENTA, intensity: 11.0, radius: 13.0 },
        components: [
          {
            type: PatrolSentinel,
            props: {
              originX: ox,
              originZ: oz,
              axisX: ax,
              axisZ: az,
              patrolRange: range,
              speed: 1.4,
              phase: i * 1.5,
            },
          },
        ],
      });
    }
  }
}
