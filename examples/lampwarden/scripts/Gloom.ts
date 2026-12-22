import { Audio } from 'phi-engine/audio';
import { Time } from 'phi-engine/game';
import { Euler, Vector2 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';
import { EFFECT_SOUNDS } from './effectSounds';
import { Courtyard } from './Courtyard';
import { groundDistance } from './distance';
import { findComponent } from './findComponent';
import { Lantern } from './Lantern';
import { PlayState } from './PlayState';
import { SafeLights } from './SafeLights';
import { Warden } from './Warden';

/** The height of the centre of a Gloom above the ground. */
export const GLOOM_HEIGHT = 0.75;

/** Hunts the warden in the dark and takes lantern oil. */
export class Gloom extends Component {
  /** The gate sets the speed for each night. */
  public speed = 0;

  public sight = 8;

  public reach = 1;

  public radius = 0.45;

  public oilTaken = 12;

  public knockback = 9;

  public secondsToRest = 2.6;

  private home = new Vector2();

  private restSeconds = 0;

  private courtyard!: Courtyard;

  private safeLights!: SafeLights;

  private warden!: Warden;

  private lantern!: Lantern;

  private playState!: PlayState;

  override onStart(): void {
    this.home = new Vector2(this.transform3d.x, this.transform3d.z);
    this.courtyard = findComponent(this.scene, Courtyard);
    this.safeLights = findComponent(this.scene, SafeLights);
    this.warden = findComponent(this.scene, Warden);
    this.lantern = findComponent(this.scene, Lantern);
    this.playState = findComponent(this.scene, PlayState);
  }

  override onFixedUpdate(dt: number): void {
    if (!this.playState.isActive) return;

    this.restSeconds = Math.max(0, this.restSeconds - dt);
    this.move(this.safeLights.avoid(this, this.chooseDirection()), dt);

    if (this.restSeconds === 0 && this.canReachWarden()) {
      this.attack();
    }
  }

  override onUpdate(_dt: number): void {
    this.transform3d.y = GLOOM_HEIGHT + Math.sin(Time.elapsed * 3 + this.home.x) * 0.08;
  }

  private chooseDirection(): Vector2 {
    const toWarden = this.directionTo(this.warden.transform3d.x, this.warden.transform3d.z);
    if (this.restSeconds > 0) return toWarden.scale(-0.6);
    if (groundDistance(this, this.warden) <= this.sight) return toWarden;
    return this.directionTo(this.home.x, this.home.y);
  }

  private directionTo(x: number, z: number): Vector2 {
    const offset = new Vector2(x - this.transform3d.x, z - this.transform3d.z);
    return offset.length() > 0.2 ? offset.normalized() : new Vector2();
  }

  private move(direction: Vector2, dt: number): void {
    const { x, y } = this.courtyard.resolve(
      this.transform3d.x + direction.x * this.speed * dt,
      this.transform3d.z + direction.y * this.speed * dt,
      this.radius,
    );
    this.transform3d.x = x;
    this.transform3d.z = y;
    if (direction.lengthSquared() > 0.01) {
      this.transform3d.setEuler(new Euler(0, Math.atan2(direction.x, direction.y), 0));
    }
  }

  private canReachWarden(): boolean {
    return (
      groundDistance(this, this.warden) <= this.reach && !this.safeLights.contains(this.warden)
    );
  }

  private attack(): void {
    const push = this.directionTo(this.warden.transform3d.x, this.warden.transform3d.z);
    this.warden.push(push.scale(this.knockback));
    this.lantern.use(this.oilTaken);
    this.restSeconds = this.secondsToRest;
    Audio.play(EFFECT_SOUNDS.hit, { bus: 'effects' });
  }
}
