import { Assets } from 'phi-engine/assets';
import { Audio } from 'phi-engine/audio';
import { Time } from 'phi-engine/game';
import { Input, Press } from 'phi-engine/input';
import { Vector2 } from 'phi-engine/math';
import { CharacterBody2D, Physics2D } from 'phi-engine/physics';
import { Camera } from 'phi-engine/render';
import type { Entity } from 'phi-engine/scene';
import { Component, Sprite2D } from 'phi-engine/scene';
import { reportScore } from './bestScore';
import { EFFECT_SOUNDS } from './effectSounds';
import { HIT_BURST, spawnHitBurst } from './hitBurst';
import { DangerRed, NeonCyan, NeonGold, NeonLime } from './palette';
import { Projectile } from './Projectile';
import { PULSES } from './pulses';
import { CRYSTAL_RADIUS, MAGNET_RADIUS, XpCrystal } from './XpCrystal';

const DASH_COOLDOWN = 1.1;

/** The size of the sensor of a bolt, in world units. */
const BOLT_RADIUS = 0.35;

const BOLT_LENGTH = 0.44;

/** The player turns to the nearest enemy nearer than this. */
const TARGET_RANGE = 15.0;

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

  private dashDir = Vector2.Right;

  private camX = 0;

  private camY = 0;

  private shake = 0;

  private body!: CharacterBody2D;

  private nearestDistance = 9999;

  private nearestTarget: Vector2 | null = null;

  /** The experience that the player needs for the next level. */
  get xpToNextLevel(): number {
    return this.level * 5;
  }

  /** How ready the dash is, from 0 just after a dash to 1 when the player can dash again. */
  get dashCharge(): number {
    return 1.0 - Math.min(1.0, this.dashCooldown / DASH_COOLDOWN);
  }

  override onStart(): void {
    Assets.preload([HIT_BURST, ...Object.values(EFFECT_SOUNDS)]);
    const body = this.get(CharacterBody2D);
    if (!body) throw new Error('The player needs a 2D character body');
    this.body = body;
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
      reportScore(this.score);
      Audio.play(EFFECT_SOUNDS.levelUp, { bus: 'effects' });
      spawnHitBurst(this.scene, this.transform2d.x, this.transform2d.y, NeonLime, 10);
      this.log(`Level up! Level ${this.level} (Score: ${this.score})`);
    }
  }

  public applyDamage(amount: number): void {
    if (this.invulnTimer > 0 || this.dashTimer > 0) return;
    this.hp -= amount;
    this.invulnTimer = 1.0;
    this.shake = 0.45;
    Audio.play(EFFECT_SOUNDS.hit, { bus: 'effects' });
    Input.vibrate(this.hp > 0 ? PULSES.hit : PULSES.shieldEmpty);
    spawnHitBurst(this.scene, this.transform2d.x, this.transform2d.y, DangerRed, 8);
    if (this.hp <= 0) {
      this.log(`Shield depleted at Level ${this.level} (Score: ${this.score}) — recharging!`);
      // #region shield-empty
      this.hp = this.maxHp;
      reportScore(this.score);
      this.score = Math.floor(this.score * 0.5);
      // #endregion shield-empty
    }
  }

  override onFixedUpdate(dt: number): void {
    this.invulnTimer = Math.max(0, this.invulnTimer - dt);
    this.dashCooldown = Math.max(0, this.dashCooldown - dt);

    const move = Input.vector('move_x', 'move_y');
    this.turn(move);
    if (Input.action('dash', Press.WasPressed) && this.dashCooldown <= 0) {
      this.dashCooldown = DASH_COOLDOWN;
      this.dashTimer = 0.16;
      this.dashDir =
        move.lengthSquared() > 0.04
          ? move.normalized()
          : Vector2.fromAngle(this.transform2d.rotation);
      this.shake = Math.max(this.shake, 0.25);
      Audio.play(EFFECT_SOUNDS.dash, { bus: 'effects' });
      spawnHitBurst(this.scene, this.transform2d.x, this.transform2d.y, NeonCyan, 6);
    }

    if (this.dashTimer > 0) {
      this.dashTimer -= dt;
      this.body.velocity = this.dashDir.scale(this.dashSpeed);
    } else {
      this.body.velocity = move.scale(this.speed);
    }
    this.body.moveAndSlide();
    this.pullCrystals(dt);
  }

  override onTriggerEnter(other: Entity): void {
    const crystal = other.getComponent(XpCrystal);
    if (!crystal) return;
    crystal.collect();
    this.grantXp(1);
  }

  /** Each crystal in the magnet gets one pull in each step, from this one query. */
  private pullCrystals(dt: number): void {
    const { position } = this.transform2d;
    // The query finds a sensor that touches the circle, so the circle leaves out its radius.
    const magnet = { kind: 'circle', radius: MAGNET_RADIUS - CRYSTAL_RADIUS } as const;
    const crystals = Physics2D.intersectShape(magnet, position, {
      mask: ['pickup'],
      includeSensors: true,
    });
    for (const crystal of crystals) {
      crystal.getComponent(XpCrystal)?.pull(position, dt);
    }
  }

  /**
   * Faces the nearest threat, or the move direction. It runs in the fixed step, because a turn
   * between two fixed steps is a teleport for physics.
   */
  private turn(move: Vector2): void {
    this.nearestDistance = 9999;
    this.nearestTarget = null;
    const range = { kind: 'circle', radius: TARGET_RANGE } as const;
    const enemies = Physics2D.intersectShape(range, this.transform2d.position, {
      mask: ['enemy'],
      includeSensors: true,
    });
    for (const enemy of enemies) {
      const d = this.transform2d.position.distanceTo(enemy.transform2d.position);
      if (d < this.nearestDistance) {
        this.nearestDistance = d;
        this.nearestTarget = enemy.transform2d.position;
      }
    }

    if (this.nearestTarget && this.nearestDistance < TARGET_RANGE) {
      this.transform2d.rotation = this.nearestTarget.sub(this.transform2d.position).angle();
    } else if (move.lengthSquared() > 0.04) {
      this.transform2d.rotation = move.angle();
    }
  }

  override onUpdate(dt: number): void {
    const sprite = this.get(Sprite2D);
    if (sprite) {
      if (this.invulnTimer > 0 && Math.floor(Time.elapsed * 24) % 2 === 0) {
        sprite.color = DangerRed.clone();
        sprite.emissive = 4.5;
      } else {
        sprite.color = NeonCyan.clone();
        sprite.emissive = 3.4;
      }
    }

    // Plasma blaster
    this.fireCooldown -= dt;
    const shouldFire =
      Input.action('shoot', Press.IsDown) ||
      (this.nearestTarget !== null && this.nearestDistance < 14.5);
    if (shouldFire && this.fireCooldown <= 0) {
      this.fireCooldown = Math.max(0.11, 0.24 - this.level * 0.015);
      const dir = Vector2.fromAngle(this.transform2d.rotation);
      const boltSpeed = 21.0;
      // The physics pose can be up to one fixed step in front of the picture of the ship.
      const from = Physics2D.interpolatedPosition(this.entity) ?? this.transform2d.position;
      this.scene.spawn({
        tag: 'projectile',
        transform2d: {
          x: from.x + dir.x * 0.85,
          y: from.y + dir.y * 0.85,
          rotation: this.transform2d.rotation,
          scaleX: BOLT_LENGTH,
          scaleY: 0.2,
          z: 0.7,
        },
        body: { kind: 'kinematic' },
        collider2d: {
          // The scale of the entity also scales the circle, by its larger side.
          shape: { kind: 'circle', radius: BOLT_RADIUS / BOLT_LENGTH },
          sensor: true,
          layers: ['projectile'],
          mask: ['enemy'],
        },
        sprite2d: { color: NeonGold, emissive: 4.5, shape: 'quad', shapeHalfSize: 0.82 },
        components: [
          {
            type: Projectile,
            props: { vx: dir.x * boltSpeed, vy: dir.y * boltSpeed, life: 1.4, damage: 1 },
          },
        ],
      });
      Audio.play(EFFECT_SOUNDS.shoot, { bus: 'effects' });
    }

    // Smooth camera follow + shake
    const shown = Physics2D.interpolatedPosition(this.entity) ?? this.transform2d.position;
    this.camX += (shown.x * 0.55 - this.camX) * Math.min(1, dt * 6.0);
    this.camY += (shown.y * 0.55 - this.camY) * Math.min(1, dt * 6.0);
    this.shake = Math.max(0, this.shake - dt * 1.4);
    const sx = Math.sin(Time.elapsed * 73.0) * this.shake * 0.4;
    const sy = Math.cos(Time.elapsed * 91.0) * this.shake * 0.4;
    Camera.set2D(this.camX + sx, this.camY + sy, { halfHeight: 11.5, layers: ['default'] });
  }
}
