import { Audio } from 'phi-engine/audio';
import { Time } from 'phi-engine/game';
import { Input } from 'phi-engine/input';
import { Color, Vector2 } from 'phi-engine/math';
import { Camera, Hud } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';
import { spawnBurst } from './ParticleFx';
import { Projectile } from './Projectile';

const ARENA_RADIUS = 17.2;

const DASH_COOLDOWN = 1.1;

export class PlayerController extends Component {
  public speed = 7.8;

  public dashSpeed = 22.0;

  public maxHp = 5;

  public hp = 5;

  public score = 0;

  public level = 1;

  public xp = 0;

  private invulnTimer = 0;

  private fireCooldown = 0;

  private dashCooldown = 0;

  private dashTimer = 0;

  private dashDir = Vector2.RIGHT;

  private camX = 0;

  private camY = 0;

  private shake = 0;

  /** The experience that the player needs for the next level. */
  get xpToNextLevel(): number {
    return this.level * 5;
  }

  /** How ready the dash is, from 0 just after a dash to 1 when the player can dash again. */
  get dashCharge(): number {
    return 1.0 - Math.min(1.0, this.dashCooldown / DASH_COOLDOWN);
  }

  override onStart(): void {
    this.hp = this.maxHp;
    this.log('Neon Survivors PlayerController initialized');
  }

  public addScore(points: number): void {
    this.score += points;
  }

  public addCameraShake(amount: number): void {
    this.shake = Math.max(this.shake, amount);
  }

  public grantXp(amount: number): void {
    this.xp += amount;
    this.score += 5;
    if (this.xp >= this.xpToNextLevel) {
      this.xp = 0;
      this.level += 1;
      this.hp = Math.min(this.maxHp, this.hp + 1);
      this.shake = 0.35;
      Audio.play('level_up');
      spawnBurst(this.scene, this.transform2d.x, this.transform2d.y, Color.NEON_LIME, 10);
      this.log(`Level up! Level ${this.level} (Score: ${this.score})`);
    }
  }

  public applyDamage(amount: number): void {
    if (this.invulnTimer > 0 || this.dashTimer > 0) return;
    this.hp -= amount;
    this.invulnTimer = 1.0;
    this.shake = 0.45;
    Audio.play('hit');
    spawnBurst(this.scene, this.transform2d.x, this.transform2d.y, Color.DANGER_RED, 8);
    if (this.hp <= 0) {
      this.log(`Shield depleted at Level ${this.level} (Score: ${this.score}) — recharging!`);
      this.hp = this.maxHp;
      this.score = Math.floor(this.score * 0.5);
    }
  }

  override onFixedUpdate(dt: number): void {
    this.invulnTimer = Math.max(0, this.invulnTimer - dt);
    this.dashCooldown = Math.max(0, this.dashCooldown - dt);

    const move = Input.vector('move_x', 'move_y');
    if (Input.actionJustPressed('dash') && this.dashCooldown <= 0) {
      this.dashCooldown = DASH_COOLDOWN;
      this.dashTimer = 0.16;
      this.dashDir =
        move.lengthSquared() > 0.04
          ? move.normalized()
          : Vector2.fromAngle(this.transform2d.rotation);
      this.shake = Math.max(this.shake, 0.25);
      Audio.play('dash');
      spawnBurst(this.scene, this.transform2d.x, this.transform2d.y, Color.NEON_CYAN, 6);
    }

    if (this.dashTimer > 0) {
      this.dashTimer -= dt;
      this.transform2d.translate(
        this.dashDir.x * this.dashSpeed * dt,
        this.dashDir.y * this.dashSpeed * dt,
      );
    } else {
      this.transform2d.translate(move.x * this.speed * dt, move.y * this.speed * dt);
    }

    // Clamp to glowing arena perimeter
    const pos = this.transform2d.position;
    if (pos.length() > ARENA_RADIUS) {
      const clamped = pos.normalized().scale(ARENA_RADIUS);
      this.transform2d.position = clamped;
    }
  }

  override onUpdate(dt: number): void {
    // Auto-target nearest threat or face movement direction
    let nearestDist = 9999;
    let nearestPos: Vector2 | null = null;
    for (const enemy of this.scene.findByTag('enemy')) {
      const d = this.transform2d.position.distanceTo(enemy.transform2d.position);
      if (d < nearestDist) {
        nearestDist = d;
        nearestPos = enemy.transform2d.position;
      }
    }

    const move = Input.vector('move_x', 'move_y');
    if (nearestPos && nearestDist < 15.0) {
      this.transform2d.rotation = nearestPos.sub(this.transform2d.position).angle();
    } else if (move.lengthSquared() > 0.04) {
      this.transform2d.rotation = move.angle();
    }

    if (this.sprite2d) {
      if (this.invulnTimer > 0 && Math.floor(Time.elapsed * 24) % 2 === 0) {
        this.sprite2d.color = Color.DANGER_RED.clone();
        this.sprite2d.emissive = 4.5;
      } else {
        this.sprite2d.color = Color.NEON_CYAN.clone();
        this.sprite2d.emissive = 3.4;
      }
    }

    // Plasma blaster
    this.fireCooldown -= dt;
    const shouldFire = Input.action('shoot') || (nearestPos !== null && nearestDist < 14.5);
    if (shouldFire && this.fireCooldown <= 0) {
      this.fireCooldown = Math.max(0.11, 0.24 - this.level * 0.015);
      const dir = Vector2.fromAngle(this.transform2d.rotation);
      const boltSpeed = 21.0;
      this.scene.spawn({
        tag: 'projectile',
        transform2d: {
          x: this.transform2d.x + dir.x * 0.85,
          y: this.transform2d.y + dir.y * 0.85,
          rotation: this.transform2d.rotation,
          scaleX: 0.44,
          scaleY: 0.2,
          z: 0.7,
        },
        sprite2d: { color: Color.NEON_GOLD, emissive: 4.5, shape: 'quad' },
        components: [
          {
            type: Projectile,
            props: { vx: dir.x * boltSpeed, vy: dir.y * boltSpeed, life: 1.4, damage: 1 },
          },
        ],
      });
      Audio.play('shoot');
    }

    // Smooth camera follow + shake
    this.camX += (this.transform2d.x * 0.55 - this.camX) * Math.min(1, dt * 6.0);
    this.camY += (this.transform2d.y * 0.55 - this.camY) * Math.min(1, dt * 6.0);
    this.shake = Math.max(0, this.shake - dt * 1.4);
    const sx = Math.sin(Time.elapsed * 73.0) * this.shake * 0.4;
    const sy = Math.cos(Time.elapsed * 91.0) * this.shake * 0.4;
    Camera.set2D(this.camX + sx, this.camY + sy, 11.5);

    // Update HUD bars
    const hpFill = this.hp / Math.max(1, this.maxHp);
    const xpFill = this.xp / this.xpToNextLevel;
    const dashFill = this.dashCharge;
    Hud.setBars(
      [
        {
          x: -0.95,
          y: 0.88,
          width: 0.34,
          height: 0.042,
          fill: hpFill,
          color: hpFill > 0.35 ? new Color(0.18, 0.88, 0.65, 0.95) : Color.DANGER_RED,
        },
        {
          x: -0.95,
          y: 0.82,
          width: 0.34,
          height: 0.026,
          fill: xpFill,
          color: Color.NEON_LIME,
        },
        {
          x: -0.95,
          y: 0.77,
          width: 0.22,
          height: 0.02,
          fill: dashFill,
          color: Color.NEON_CYAN,
        },
      ],
      `Lv ${this.level} | Score ${this.score} | HP ${this.hp}/${this.maxHp}`,
    );
  }
}
