import { Component } from 'phi-engine/scene';
import { spawnCrystal } from './crystals';
import { EnemyChaser } from './EnemyChaser';
import { NeonMagenta, NeonOrange } from './palette';
import { PlayerController } from './PlayerController';

export class WaveSpawner extends Component {
  public maxEnemies = 24;

  public initialWave = 8;

  private spawnTimer = 0.6;

  private rng = 133742;

  private rand(): number {
    // The product stays below 2 ** 53, so the remainder is exact.
    this.rng = (this.rng * 1664525 + 1013904223) % 4294967296;
    return this.rng / 4294967296;
  }

  private spawnEnemy(angle: number, dist: number, kind: 'swarmer' | 'tank'): void {
    const isTank = kind === 'tank';
    const scale = isTank ? 0.92 : 0.58;
    const radius = isTank ? 0.95 : 0.62;
    this.scene.spawn({
      name: isTank ? 'NeonTank' : 'NeonSwarmer',
      tag: 'enemy',
      transform2d: {
        x: Math.cos(angle) * dist,
        y: Math.sin(angle) * dist,
        scaleX: scale,
        scaleY: scale,
        z: 0.2,
      },
      body: { kind: 'kinematic' },
      collider2d: {
        // The scale of the entity also scales the circle.
        shape: { kind: 'circle', radius: radius / scale },
        sensor: true,
        layers: ['enemy'],
        mask: ['player', 'projectile'],
      },
      sprite2d: {
        color: isTank ? NeonOrange : NeonMagenta,
        emissive: isTank ? 2.8 : 3.1,
        shape: isTank ? 'quad' : 'diamond',
        shapeHalfSize: 0.82,
      },
      components: [
        {
          type: EnemyChaser,
          props: {
            kind,
            hp: isTank ? 3 : 1,
            speed: isTank ? 2.4 : 4.2 + this.rand() * 1.1,
            scoreValue: isTank ? 30 : 10,
          },
        },
      ],
    });
  }

  override onStart(): void {
    for (let i = 0; i < this.initialWave; i += 1) {
      const a = (i / this.initialWave) * Math.PI * 2 + 0.3;
      this.spawnEnemy(a, 7.5 + (i % 3) * 1.8, i % 3 === 0 ? 'tank' : 'swarmer');
    }

    for (let i = 0; i < 5; i += 1) {
      const a = (i / 5) * Math.PI * 2 + 0.9;
      spawnCrystal(this.scene, Math.cos(a) * 4.8, Math.sin(a) * 4.8, i * 1.2, 3.4);
    }
  }

  override onUpdate(dt: number): void {
    this.spawnTimer -= dt;
    if (this.spawnTimer > 0) return;

    const currentEnemies = this.scene.findByTag('enemy').length;
    if (currentEnemies >= this.maxEnemies) return;

    const level = this.scene.findByName('Player')?.getComponent(PlayerController)?.level ?? 1;
    this.spawnTimer = Math.max(0.38, 0.95 - level * 0.05);
    const angle = this.rand() * Math.PI * 2;
    const kind = this.rand() < 0.26 ? 'tank' : 'swarmer';
    this.spawnEnemy(angle, 12.5 + this.rand() * 3.0, kind);
  }
}
