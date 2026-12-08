import { Color } from 'phi-engine/math';
import { Component, Sprite2D, type SceneAccessor } from 'phi-engine/scene';

export class ParticleFx extends Component {
  public vx = 0;

  public vy = 0;

  public life = 0.35;

  public maxLife = 0.35;

  public startScale = 0.3;

  public endScale = 0.05;

  public baseEmissive = 3.8;

  override onUpdate(dt: number): void {
    this.transform2d.translate(this.vx * dt, this.vy * dt);
    this.vx *= 0.92;
    this.vy *= 0.92;
    this.life -= dt;
    if (this.life <= 0) {
      this.entity.destroy();
      return;
    }

    const t = 1.0 - this.life / Math.max(this.maxLife, 0.001);
    const scale = this.startScale + (this.endScale - this.startScale) * t;
    this.transform2d.setScale(scale);
    this.transform2d.rotation += 4.0 * dt;

    const sprite = this.get(Sprite2D);
    if (sprite) {
      const alpha = Math.max(0, 1.0 - t);
      sprite.color.a = alpha;
      sprite.emissive = this.baseEmissive * (0.4 + 0.6 * alpha);
    }
  }
}

export function spawnBurst(
  scene: SceneAccessor,
  x: number,
  y: number,
  color: Color,
  shardCount: number,
): void {
  scene.spawn({
    tag: 'fx',
    transform2d: { x, y, scaleX: 0.45, scaleY: 0.45, z: 0.4 },
    sprite2d: { color: color.withAlpha(0.9), emissive: 3.6, shape: 'ring' },
    components: [
      {
        type: ParticleFx,
        props: { life: 0.32, maxLife: 0.32, startScale: 0.45, endScale: 2.7, baseEmissive: 3.6 },
      },
    ],
  });

  for (let i = 0; i < shardCount; i += 1) {
    const angle = (i / Math.max(1, shardCount)) * Math.PI * 2 + (x + y) * 0.37;
    const speed = 4.5 + (i % 3) * 2.6;
    scene.spawn({
      tag: 'fx',
      transform2d: { x, y, rotation: angle, scaleX: 0.28, scaleY: 0.28, z: 0.6 },
      sprite2d: { color: color.clone(), emissive: 3.8, shape: i % 2 === 0 ? 'diamond' : 'circle' },
      components: [
        {
          type: ParticleFx,
          props: {
            vx: Math.cos(angle) * speed,
            vy: Math.sin(angle) * speed,
            life: 0.35,
            maxLife: 0.35,
            startScale: 0.28,
            endScale: 0.04,
            baseEmissive: 3.8,
          },
        },
      ],
    });
  }
}
