import { Audio } from 'phi-engine/audio';
import { Time } from 'phi-engine/game';
import { Input } from 'phi-engine/input';
import { Color, Vector3 } from 'phi-engine/math';
import { Camera, Hud } from 'phi-engine/render';
import { Component } from 'phi-engine/scene';

export class HoverCraftController extends Component {
  public maxSpeed = 13.0;

  public acceleration = 42.0;

  public drag = 5.5;

  public jumpForce = 10.5;

  public gravity = 26.0;

  public hoverHeight = 0.85;

  public arenaHalfSize = 13.5;

  public maxHp = 4;

  public hp = 4;

  public score = 0;

  public level = 1;

  private vx = 0;

  private vy = 0;

  private vz = 0;

  private boostEnergy = 1.0;

  private boostTimer = 0;

  private invulnTimer = 0;

  private camPos = new Vector3(0, 7.2, 13.5);

  override onStart(): void {
    this.hp = this.maxHp;
    this.log('Crystal Runner 3D ready — WASD/Arrows to pilot, Space to jump, Shift to boost');
  }

  public collectShard(points: number): void {
    this.score += points;
    const nextLevel = 1 + Math.floor(this.score / 50);
    if (nextLevel > this.level) {
      this.level = nextLevel;
      this.hp = Math.min(this.maxHp, this.hp + 1);
      Audio.play('level_up');
      this.log(`Reached Level ${this.level} (Score: ${this.score})`);
    } else {
      Audio.play('pickup');
    }
  }

  public takeHit(knockX: number, knockZ: number): void {
    if (this.invulnTimer > 0 || this.boostTimer > 0) return;
    this.hp -= 1;
    this.invulnTimer = 1.1;
    this.vx += knockX * 14.0;
    this.vz += knockZ * 14.0;
    this.vy = 5.5;
    Audio.play('hit');
    if (this.hp <= 0) {
      this.log(`Hull breached at Score ${this.score} — resetting shield!`);
      this.hp = this.maxHp;
      this.score = Math.floor(this.score * 0.5);
    }
  }

  override onFixedUpdate(dt: number): void {
    this.invulnTimer = Math.max(0, this.invulnTimer - dt);
    this.boostTimer = Math.max(0, this.boostTimer - dt);
    this.boostEnergy = Math.min(1.0, this.boostEnergy + dt * 0.28);

    const ix = Input.axis('move_x');
    const iz = Input.axis('move_z');
    const inputLen = Math.hypot(ix, iz);
    const nx = inputLen > 1 ? ix / inputLen : ix;
    const nz = inputLen > 1 ? iz / inputLen : iz;

    if (Input.actionJustPressed('boost') && this.boostEnergy >= 0.45) {
      this.boostEnergy -= 0.45;
      this.boostTimer = 0.28;
      const bx = inputLen > 0.1 ? nx : Math.sin(this.transform3d.rotY);
      const bz = inputLen > 0.1 ? nz : -Math.cos(this.transform3d.rotY);
      this.vx = bx * 24.0;
      this.vz = bz * 24.0;
      Audio.play('dash');
    }

    this.vx += nx * this.acceleration * dt;
    this.vz += nz * this.acceleration * dt;

    const damp = Math.exp(-this.drag * dt);
    this.vx *= damp;
    this.vz *= damp;

    const speedCap = this.boostTimer > 0 ? 25.0 : this.maxSpeed;
    const horizSpeed = Math.hypot(this.vx, this.vz);
    if (horizSpeed > speedCap) {
      this.vx = (this.vx / horizSpeed) * speedCap;
      this.vz = (this.vz / horizSpeed) * speedCap;
    }

    // Vertical jump & gravity
    const grounded = this.transform3d.y <= this.hoverHeight + 0.03;
    if (grounded && Input.actionJustPressed('jump')) {
      this.vy = this.jumpForce;
      Audio.play('jump');
    }
    this.vy -= this.gravity * dt;

    this.transform3d.translate(this.vx * dt, this.vy * dt, this.vz * dt);
    if (this.transform3d.y < this.hoverHeight) {
      this.transform3d.y = this.hoverHeight;
      this.vy = 0;
    }

    // Arena walls bounce cleanly
    const limit = this.arenaHalfSize;
    if (Math.abs(this.transform3d.x) > limit) {
      this.transform3d.x = Math.sign(this.transform3d.x) * limit;
      this.vx *= -0.4;
    }
    if (Math.abs(this.transform3d.z) > limit) {
      this.transform3d.z = Math.sign(this.transform3d.z) * limit;
      this.vz *= -0.4;
    }

    // Yaw toward movement + bank tilt on steering
    if (horizSpeed > 0.4) {
      this.transform3d.rotY = Math.atan2(this.vx, this.vz);
    }
    this.transform3d.rotZ = -nx * 0.25;
  }

  override onUpdate(dt: number): void {
    // Hit flash / boost glow feedback
    if (this.mesh3d) {
      if (this.invulnTimer > 0 && Math.floor(Time.elapsed * 20) % 2 === 0) {
        this.mesh3d.emissive = Color.DANGER_RED.clone();
        this.mesh3d.emissiveStrength = 3.2;
      } else if (this.boostTimer > 0) {
        this.mesh3d.emissive = Color.NEON_GOLD.clone();
        this.mesh3d.emissiveStrength = 3.0;
      } else {
        this.mesh3d.emissive = Color.NEON_CYAN.clone();
        this.mesh3d.emissiveStrength = 1.7;
      }
    }

    // Smooth third-person follow camera
    const p = this.transform3d.position;
    const desiredCam = new Vector3(p.x * 0.72, p.y + 6.4, p.z + 11.2);
    this.camPos = this.camPos.lerp(desiredCam, Math.min(1, dt * 6.0));
    Camera.set3D(this.camPos, new Vector3(p.x * 0.85, p.y + 0.6, p.z - 1.5), 50.0);

    // HUD bars: Hull HP + Boost Energy
    const hpFill = this.hp / Math.max(1, this.maxHp);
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
          width: 0.26,
          height: 0.026,
          fill: this.boostEnergy,
          color: Color.NEON_CYAN,
        },
      ],
      `Lv ${this.level} | Score ${this.score} | Hull ${this.hp}/${this.maxHp}`,
    );
  }
}
